//! Running a plugin's contributed command in a WebAssembly sandbox.
//!
//! # Why WebAssembly
//!
//! A plugin is untrusted code. Running JavaScript in a webview or a Node
//! process would leave the shell's filesystem, network and process APIs one
//! prototype trick away. A WebAssembly module has no ambient capabilities at
//! all: it cannot open a file, open a socket, read an environment variable or
//! start a process unless the host explicitly links that function into it.
//! This runner links only five host functions, and every one of them checks the
//! manifest's declared permissions at the call boundary:
//!
//! * `girsa.emit` / `girsa.log` — append text to the command's output;
//! * `girsa.storage_get` / `girsa.storage_set` / `girsa.storage_remove` —
//!   the plugin's private key-value store, only with `permissions.storage`;
//! * `girsa.call` — a bridge command, only when named in
//!   `permissions.commands`, and only when the shell supplies a bridge;
//! * `girsa.fetch` — an https GET, only to a host in `permissions.network`,
//!   with redirects disabled and a response size cap.
//!
//! Anything else the module imports fails instantiation. Execution has a fuel
//! budget, a linear-memory ceiling and an output cap, so a loop or an allocating
//! module ends as an error rather than as a hung or exhausted shell.
//!
//! The module ABI is documented in `docs/plugin-format.md`: the handler is an
//! exported `() -> i32` function (0 for success), and host calls return 0 on
//! success or a negative status. A host call leaves its result in a host-side
//! buffer; `girsa.result_len()` and `girsa.result_copy(ptr, max)` read it.

use std::sync::Arc;

use wasmi::{
    Caller, Config, Engine, Extern, Linker, Module, Store, StoreLimits, StoreLimitsBuilder,
};

use crate::manifest::{check_relative_path, Manifest};
use crate::registry::{PluginError, Registry};

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;

/// Wasm instructions one command may spend.
pub const FUEL_LIMIT: u64 = 20_000_000;
/// The most linear memory one plugin instance may have, in bytes.
pub const MAX_MEMORY_BYTES: usize = 8 * 1024 * 1024;
/// The most table elements one plugin instance may have.
pub const MAX_TABLE_ELEMENTS: usize = 1024;
/// The largest argument or result a single host call may carry.
pub const MAX_CALL_BYTES: usize = 64 * 1024;
/// The most output one command may emit.
pub const MAX_OUTPUT_BYTES: usize = 64 * 1024;
/// The most a plugin may download in one fetch.
pub const MAX_FETCH_BYTES: u64 = 512 * 1024;
/// The largest command module read from disk.
pub const MAX_MODULE_BYTES: u64 = 4 * 1024 * 1024;
/// How long a plugin's network request waits.
const FETCH_PATIENCE: std::time::Duration = std::time::Duration::from_secs(8);

/// A bridge command the shell is willing to offer plugins. The runner checks
/// the manifest's command permission before calling this; the shell still owns
/// what each command does.
pub trait Bridge: Send + Sync {
    fn call(&self, command: &str, args: &str) -> Result<String, String>;
}

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error(transparent)]
    Plugin(#[from] PluginError),
    #[error("plugin '{0}' is switched off")]
    Disabled(String),
    #[error("plugin '{0}' does not contribute a command called '{1}'")]
    NoSuchCommand(String, String),
    #[error("plugin '{0}' command '{1}' has no module and handler to run")]
    NoModule(String, String),
    #[error("the plugin module is not allowed: {0}")]
    ModuleRefused(String),
    #[error("the plugin module could not be loaded: {0}")]
    Module(String),
    #[error("the plugin stopped before finishing: {0}")]
    Failed(String),
}

/// What a command returned.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunOutcome {
    /// The handler's own return value: 0 is success.
    pub status: i32,
    /// Everything the command emitted or logged, capped at [`MAX_OUTPUT_BYTES`].
    pub output: String,
}

struct HostState {
    manifest: Manifest,
    registry: Registry,
    plugin_id: String,
    bridge: Option<Arc<dyn Bridge>>,
    last: Vec<u8>,
    output: Vec<u8>,
    limits: StoreLimits,
}

fn read_string(caller: &mut Caller<'_, HostState>, ptr: i32, len: i32) -> Option<String> {
    let ptr = usize::try_from(ptr).ok()?;
    let len = usize::try_from(len).ok()?;
    if len > MAX_CALL_BYTES {
        return None;
    }
    let end = ptr.checked_add(len)?;
    let memory = caller.get_export("memory")?.into_memory()?;
    let bytes = memory.data(caller).get(ptr..end)?;
    String::from_utf8(bytes.to_vec()).ok()
}

fn push_output(state: &mut HostState, text: &str) -> i32 {
    if state.output.len() >= MAX_OUTPUT_BYTES {
        return -1;
    }
    let room = MAX_OUTPUT_BYTES - state.output.len();
    let take = text.len().min(room);
    state.output.extend_from_slice(&text.as_bytes()[..take]);
    if take < text.len() {
        state.output.extend_from_slice(b"\n[output truncated]");
    }
    0
}

fn with_str(
    caller: &mut Caller<'_, HostState>,
    ptr: i32,
    len: i32,
    work: impl FnOnce(&mut HostState, &str) -> i32,
) -> i32 {
    let Some(text) = read_string(caller, ptr, len) else {
        return -1;
    };
    work(caller.data_mut(), &text)
}

fn with_two(
    caller: &mut Caller<'_, HostState>,
    a_ptr: i32,
    a_len: i32,
    b_ptr: i32,
    b_len: i32,
    work: impl FnOnce(&mut HostState, &str, &str) -> i32,
) -> i32 {
    let (Some(a), Some(b)) = (
        read_string(caller, a_ptr, a_len),
        read_string(caller, b_ptr, b_len),
    ) else {
        return -1;
    };
    work(caller.data_mut(), &a, &b)
}

fn host_storage_get(caller: &mut Caller<'_, HostState>, key_ptr: i32, key_len: i32) -> i32 {
    with_str(caller, key_ptr, key_len, |state, key| {
        if !state.manifest.permissions.storage {
            state.last = b"the plugin did not declare the storage permission".to_vec();
            return -2;
        }
        match state.registry.kv_get(&state.plugin_id, key) {
            Ok(Some(value)) => {
                state.last = value.into_bytes();
                0
            }
            Ok(None) => {
                state.last.clear();
                1
            }
            Err(e) => {
                state.last = e.to_string().into_bytes();
                -1
            }
        }
    })
}

fn host_storage_set(
    caller: &mut Caller<'_, HostState>,
    key_ptr: i32,
    key_len: i32,
    val_ptr: i32,
    val_len: i32,
) -> i32 {
    with_two(
        caller,
        key_ptr,
        key_len,
        val_ptr,
        val_len,
        |state, key, value| {
            if !state.manifest.permissions.storage {
                state.last = b"the plugin did not declare the storage permission".to_vec();
                return -2;
            }
            match state.registry.kv_set(&state.plugin_id, key, value) {
                Ok(()) => 0,
                Err(e) => {
                    state.last = e.to_string().into_bytes();
                    -1
                }
            }
        },
    )
}

fn host_storage_remove(caller: &mut Caller<'_, HostState>, key_ptr: i32, key_len: i32) -> i32 {
    with_str(caller, key_ptr, key_len, |state, key| {
        if !state.manifest.permissions.storage {
            state.last = b"the plugin did not declare the storage permission".to_vec();
            return -2;
        }
        match state.registry.kv_remove(&state.plugin_id, key) {
            Ok(()) => 0,
            Err(e) => {
                state.last = e.to_string().into_bytes();
                -1
            }
        }
    })
}

fn host_call(
    caller: &mut Caller<'_, HostState>,
    name_ptr: i32,
    name_len: i32,
    args_ptr: i32,
    args_len: i32,
) -> i32 {
    with_two(
        caller,
        name_ptr,
        name_len,
        args_ptr,
        args_len,
        |state, name, args| {
            if !state.manifest.allows_command(name) {
                state.last = format!("command '{name}' is not permitted").into_bytes();
                return -2;
            }
            let Some(bridge) = state.bridge.clone() else {
                state.last = b"no bridge command is available here".to_vec();
                return -3;
            };
            match bridge.call(name, args) {
                Ok(result) => {
                    state.last = result.into_bytes();
                    0
                }
                Err(e) => {
                    state.last = e.into_bytes();
                    -1
                }
            }
        },
    )
}

/// One validated https GET to a host the manifest allows.
fn allowed_fetch(manifest: &Manifest, url: &str) -> Result<(String, Vec<u8>), String> {
    let parsed = url::Url::parse(url).map_err(|_| "the url could not be read".to_string())?;
    if parsed.scheme() != "https" {
        return Err("plugins may only fetch over https".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("a plugin url may not carry credentials".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "the url has no host".to_string())?
        .to_ascii_lowercase();
    if !manifest.allows_host(&host) {
        return Err(format!("host '{host}' is not in the network permission"));
    }
    let mut response = ureq::get(url)
        .header("User-Agent", "girsa-plugin")
        .config()
        .max_redirects(0)
        .timeout_global(Some(FETCH_PATIENCE))
        .build()
        .call()
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("the server answered {}", response.status()));
    }
    if let Some(length) = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
    {
        if length > MAX_FETCH_BYTES {
            return Err(format!("the answer is larger than {MAX_FETCH_BYTES} bytes"));
        }
    }
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_FETCH_BYTES)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    Ok((host, body))
}

fn host_fetch(caller: &mut Caller<'_, HostState>, url_ptr: i32, url_len: i32) -> i32 {
    with_str(caller, url_ptr, url_len, |state, url| {
        let manifest = state.manifest.clone();
        match allowed_fetch(&manifest, url) {
            Ok((_host, body)) => {
                state.last = body;
                0
            }
            Err(e) => {
                state.last = e.into_bytes();
                -1
            }
        }
    })
}

fn host_emit(caller: &mut Caller<'_, HostState>, ptr: i32, len: i32) -> i32 {
    with_str(caller, ptr, len, push_output)
}

fn host_log(caller: &mut Caller<'_, HostState>, ptr: i32, len: i32) -> i32 {
    with_str(caller, ptr, len, |state, text| {
        let before = state.output.len();
        let code = push_output(state, text);
        if code == 0 && state.output.len() > before {
            let _ = push_output(state, "\n");
        }
        code
    })
}

fn host_result_len(caller: &Caller<'_, HostState>) -> i32 {
    i32::try_from(caller.data().last.len()).unwrap_or(i32::MAX)
}

fn host_result_copy(mut caller: Caller<'_, HostState>, ptr: i32, max: i32) -> i32 {
    let Some(ptr) = usize::try_from(ptr).ok() else {
        return -1;
    };
    let Some(max) = usize::try_from(max).ok() else {
        return -1;
    };
    let bytes = {
        let state = caller.data();
        let take = state.last.len().min(max);
        state.last[..take].to_vec()
    };
    let Some(memory) = caller.get_export("memory").and_then(Extern::into_memory) else {
        return -1;
    };
    match memory.write(&mut caller, ptr, &bytes) {
        Ok(()) => i32::try_from(bytes.len()).unwrap_or(-1),
        Err(_) => -1,
    }
}

/// Load and run one contributed command of an installed plugin.
pub fn run_command(
    registry: &Registry,
    plugin_id: &str,
    command_name: &str,
    bridge: Option<Arc<dyn Bridge>>,
) -> Result<RunOutcome, RunError> {
    let installed = registry.get(plugin_id)?;
    if !installed.enabled {
        return Err(RunError::Disabled(plugin_id.to_string()));
    }
    let manifest = installed.manifest;
    let command = manifest
        .contributes
        .commands
        .iter()
        .find(|c| c.name == command_name)
        .ok_or_else(|| RunError::NoSuchCommand(plugin_id.to_string(), command_name.to_string()))?;
    let (Some(module_path), Some(handler)) =
        (command.module.as_deref(), command.handler.as_deref())
    else {
        return Err(RunError::NoModule(
            plugin_id.to_string(),
            command_name.to_string(),
        ));
    };
    check_relative_path("contributes.commands.module", module_path)
        .map_err(|e| RunError::ModuleRefused(e.said))?;
    let file = registry.plugin_file(plugin_id, module_path)?;
    let size = std::fs::metadata(&file)
        .map_err(|e| RunError::Module(format!("{}: {e}", file.display())))?
        .len();
    if size > MAX_MODULE_BYTES {
        return Err(RunError::ModuleRefused(format!(
            "the module is larger than {MAX_MODULE_BYTES} bytes"
        )));
    }
    let bytes = std::fs::read(&file).map_err(|e| RunError::Module(e.to_string()))?;

    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, &bytes).map_err(|e| RunError::Module(e.to_string()))?;

    let limits = StoreLimitsBuilder::new()
        .memory_size(MAX_MEMORY_BYTES)
        .table_elements(MAX_TABLE_ELEMENTS)
        .memories(1)
        .tables(1)
        .instances(1)
        .build();
    let state = HostState {
        manifest: manifest.clone(),
        registry: registry.clone(),
        plugin_id: plugin_id.to_string(),
        bridge,
        last: Vec::new(),
        output: Vec::new(),
        limits,
    };
    let mut store = Store::new(&engine, state);
    store.limiter(|state| &mut state.limits);
    store
        .set_fuel(FUEL_LIMIT)
        .map_err(|e| RunError::Failed(e.to_string()))?;

    let mut linker: Linker<HostState> = Linker::new(&engine);
    linker
        .func_wrap(
            "girsa",
            "emit",
            |mut caller: Caller<'_, HostState>, ptr: i32, len: i32| -> i32 {
                host_emit(&mut caller, ptr, len)
            },
        )
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "log",
                |mut caller: Caller<'_, HostState>, ptr: i32, len: i32| -> i32 {
                    host_log(&mut caller, ptr, len)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "storage_get",
                |mut caller: Caller<'_, HostState>, ptr: i32, len: i32| -> i32 {
                    host_storage_get(&mut caller, ptr, len)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "storage_set",
                |mut caller: Caller<'_, HostState>, kp: i32, kl: i32, vp: i32, vl: i32| -> i32 {
                    host_storage_set(&mut caller, kp, kl, vp, vl)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "storage_remove",
                |mut caller: Caller<'_, HostState>, ptr: i32, len: i32| -> i32 {
                    host_storage_remove(&mut caller, ptr, len)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "call",
                |mut caller: Caller<'_, HostState>, np: i32, nl: i32, ap: i32, al: i32| -> i32 {
                    host_call(&mut caller, np, nl, ap, al)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "fetch",
                |mut caller: Caller<'_, HostState>, ptr: i32, len: i32| -> i32 {
                    host_fetch(&mut caller, ptr, len)
                },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "result_len",
                |caller: Caller<'_, HostState>| -> i32 { host_result_len(&caller) },
            )
        })
        .and_then(|l| {
            l.func_wrap(
                "girsa",
                "result_copy",
                |caller: Caller<'_, HostState>, ptr: i32, max: i32| -> i32 {
                    host_result_copy(caller, ptr, max)
                },
            )
        })
        .map_err(|e| RunError::Module(e.to_string()))?;

    let instance = linker
        .instantiate_and_start(&mut store, &module)
        .map_err(|e| RunError::Failed(e.to_string()))?;
    let handler = instance
        .get_typed_func::<(), i32>(&store, handler)
        .map_err(|e| RunError::Failed(format!("no handler '{handler}': {e}")))?;
    let status = handler.call(&mut store, ()).map_err(|e| {
        let message = e.to_string();
        if message.contains("fuel") {
            RunError::Failed(format!("the command used its fuel budget ({message})"))
        } else {
            RunError::Failed(message)
        }
    })?;
    let state = store.into_data();
    let output = String::from_utf8_lossy(&state.output).into_owned();
    Ok(RunOutcome { status, output })
}
