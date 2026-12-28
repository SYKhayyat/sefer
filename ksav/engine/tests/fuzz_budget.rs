//! The generated-corpus budget test, in a test binary of its own.
//!
//! The budget is charged to **process CPU time**, not the wall clock: a loaded
//! machine may deschedule a millisecond compile for twenty seconds without the
//! compile costing anything, and the wall-clock budget failed under load (#99).
//! The process clock also counts Typst's layout worker threads, which a
//! per-thread clock would miss. Because the process clock includes every test
//! running beside it, this test lives in its own binary with no other tests to
//! compete for the process's CPU time.

mod common;

use std::time::Duration;

use common::fuzz_corpus::{document, Family};
use ksav_engine::{probe, DocConfig};

/// How much CPU time one generated document may take. Generous:
/// `tests/nesting.rs` measures a 20,000-bracket document at about a second in a
/// debug build, and the generated ones are shorter than that.
const BUDGET: Duration = Duration::from_secs(20);

/// How many documents of each family.
const SEEDS: u64 = 400;

/// The CPU time this process has used so far.
///
/// Wall-clock time cannot tell a compile that spins from one that was merely
/// descheduled on a loaded machine, and a thread clock misses Typst's layout
/// workers (#99). Both Windows and Unix expose the process's user and system
/// time without a dependency; other targets fall back to elapsed wall time.
#[cfg(windows)]
fn cpu_time() -> Duration {
    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    impl FileTime {
        fn ticks(&self) -> u64 {
            (u64::from(self.high) << 32) | u64::from(self.low)
        }
    }
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut core::ffi::c_void;
        fn GetProcessTimes(
            process: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let mut creation = FileTime { low: 0, high: 0 };
    let mut exit = FileTime { low: 0, high: 0 };
    let mut kernel = FileTime { low: 0, high: 0 };
    let mut user = FileTime { low: 0, high: 0 };
    // SAFETY: the process pseudo-handle needs no closing, and all four pointers
    // point at live FILETIME values for the duration of the call.
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return Duration::ZERO;
    }
    Duration::from_nanos(
        kernel
            .ticks()
            .saturating_add(user.ticks())
            .saturating_mul(100),
    )
}

/// The CPU time this process has used so far.
#[cfg(unix)]
fn cpu_time() -> Duration {
    #[repr(C)]
    struct Timeval {
        seconds: core::ffi::c_long,
        microseconds: core::ffi::c_long,
    }
    // Larger than any platform's `struct rusage`: `getrusage` fills its own
    // layout and we read only the shared leading two `timeval`s.
    #[repr(C)]
    struct Rusage {
        user: Timeval,
        system: Timeval,
        rest: [core::ffi::c_long; 64],
    }
    unsafe extern "C" {
        fn getrusage(who: i32, usage: *mut Rusage) -> i32;
    }
    let mut usage = Rusage {
        user: Timeval {
            seconds: 0,
            microseconds: 0,
        },
        system: Timeval {
            seconds: 0,
            microseconds: 0,
        },
        rest: [0; 64],
    };
    // SAFETY: `RUSAGE_SELF` is 0 on every Unix, and `usage` is a zeroed buffer
    // with room for the structure.
    let ok = unsafe { getrusage(0, &mut usage) };
    if ok != 0 {
        return Duration::ZERO;
    }
    let seconds = usage.user.seconds.saturating_add(usage.system.seconds) as u64;
    let micros = usage
        .user
        .microseconds
        .saturating_add(usage.system.microseconds) as u64;
    Duration::from_secs(seconds) + Duration::from_micros(micros)
}

/// Wall time for targets with neither API.
#[cfg(not(any(windows, unix)))]
fn cpu_time() -> Duration {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed()
}

#[test]
fn a_generated_corpus_of_documents_all_come_back_with_a_verdict() {
    let cfg = DocConfig::default();
    let mut slowest = Duration::ZERO;
    let mut slowest_seed = 0;
    let mut ok_count = 0usize;
    let mut compiled_documents = 0usize;
    for (seed, family) in (1..=SEEDS)
        .map(|s| (s, Family::Document))
        .chain((1..=SEEDS).map(|s| (s, Family::Fragment)))
    {
        let body = document(seed, family);
        let started = cpu_time();
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| probe::layout(&body, &cfg)));
        let elapsed = cpu_time().saturating_sub(started);
        match outcome {
            Ok(Ok(_)) => {
                ok_count += 1;
                if family == Family::Document {
                    compiled_documents += 1;
                }
            }
            Ok(Err(diags)) => {
                assert!(
                    !diags.is_empty(),
                    "seed {seed} {family:?}: a failed compile must say why. Document:\n{body:?}"
                );
                // A diagnostic's line has to be a line of **this** document.
                //
                // Nothing crashes if it is not — the writer sees an error
                // pointing past the end of their own text and has nowhere to fix
                // it, which is the kind of wrong that a "the compile cannot be
                // wrong" test never catches. The offset conversion prepends the
                // prelude and subtracts it again, so off-by-one and
                // off-by-a-prelude are both live possibilities here.
                let lines = body.lines().count().max(1);
                // The last line may be one past `lines()`, and that is correct for
                // the same reason the column may be one past the width: a document
                // ending in a newline has an empty last line that `lines()` does not
                // count, and an error at the end of the text is pointed at it. Seed
                // 437 (5,000-document sweep) is what said so.
                for d in &diags {
                    if let Some(line) = d.line {
                        assert!(
                            (1..=lines + 1).contains(&line),
                            "seed {seed} {family:?}: a diagnostic points at line {line} of a \
                             {lines}-line document. Message: {}. Document:\n{body:?}",
                            d.message
                        );
                    }
                    // The column may be one past the last character, and that is
                    // correct rather than an off-by-one: a missing comma is pointed
                    // at the place it belongs, which is the end of the line. The
                    // first version of this assertion said `<= width` and seed 23
                    // reddened on a document whose error was exactly that.
                    if let (Some(column), Some(line)) = (d.column, d.line) {
                        let width = body
                            .lines()
                            .nth(line.saturating_sub(1))
                            .map(|l| l.chars().count())
                            .unwrap_or(0);
                        assert!(
                            column >= 1 && column <= width + 1,
                            "seed {seed} {family:?}: a diagnostic points at column {column} of a \
                             {width}-character line ({line}). Message: {}. Document:\n{body:?}",
                            d.message
                        );
                    }
                }
            }
            Err(_) => panic!(
                "seed {seed} {family:?}: this document panicked the engine. Document:\n{body:?}\n\
                 Run `document({seed}, Family::{family:?})` in tests/common/fuzz_corpus.rs to get \
                 it back."
            ),
        }
        assert!(
            elapsed < BUDGET,
            "seed {seed} {family:?} took {elapsed:?} of CPU time, past the {BUDGET:?} \
             budget — a compile that never finishes is a stalled window rather than a crash, \
             and it still stops a writer. Document:\n{body:?}"
        );
        if elapsed > slowest {
            slowest = elapsed;
            slowest_seed = seed;
        }
    }
    println!(
        "{SEEDS} documents + {SEEDS} fragments, slowest seed {slowest_seed} at {slowest:?}, \
         {ok_count} compiled, {compiled_documents} of them from the document family"
    );
    // The anti-vacuity assertion: if the well-formed family stopped compiling,
    // this test would still pass 800 times while exercising only the parser's
    // error path — a fence around a corpus that had stopped being a corpus.
    assert!(
        compiled_documents > SEEDS as usize / 2,
        "only {compiled_documents} of {SEEDS} well-formed documents compiled — the generator \
         is producing fragments, so this test is not reaching layout"
    );
}
