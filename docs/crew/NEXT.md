# Start here in a new chat (state on 2026-12-24)

Read `README.md` (how we work) first, then this.

## First things to do
1. Check CI on `SYKhayyat/ksav` `work/kint` (5af7333b, run 51577196215). If green,
   merge it to `main`, then close the issues it fixes. Pushing again cancels a run.
2. Re-run the full check (`gate-kint.sh`); it has not run since the last merges.
3. Finish typing-ahead (`refs/archive/work/kovertake`, task in
   `history/kovertake-task.md`): a key pressed while an edit is still waiting on the
   engine must not overtake it.
4. Check whether Ctrl+Enter inside a note really does nothing
   (`ksav/app/test/rules/noteswriter.mjs`, UAT 9).
5. Bring `work/kint` into this repo, then build and check `work/gmerge` (Girsa).

## Smaller open items
- `_ls_templated_markers` in `ksav/engine/typst/ksav.typ` stops at 9 list levels.
- One UI pass with the owner: `history/ui-pass.md`.
- Owner actions, never done without a yes: the email in `history/notes/otzar-issue.md`
  (#66), upstream Typst reports (#386, #387).

## Design
`design/ksav-design-v3.md` (and `ksav-design.md`) are a draft with open questions,
meant for the owner or Opus. On 2026-12-23 the owner told the directing chat to leave
them alone until told otherwise. The bar: cohesive and very flexible software design,
"an Emacs, not a Notepad"; notes, note boxes and headings nest without limit.

## The owner's rulings
- Shaul decides product and UI questions; ask UI changes together, in one pass.
- Many writers, few builds. Work fast; test only when needed.
- No metered tools (web, subagents, images) without an explicit yes. free-pi writing
  the code, past its 40-turn pause, is approved.
- #443/#238: engine behind the request boundary, lean toward Rust; delete each
  TypeScript copy before merging.
- #386/#387: warn the writer and report upstream (show the text first). #425: fix the
  PDF text ourselves and report. #277: writer picks one or two documents for parallel
  texts. #305: keep LaTeX and ConTeXt. #44: writer picks a shemos replacement table.
  #66: writer chooses how much to insert. #323: pin last year's TeX Live. #318: keep
  serve's web UI and the Emacs rule. #316: delete the Docker path.
- Export: real docx, PDF, HTML, Org and other normal formats. Dictionaries:
  open-licensed only. Biographies: open data with sources. Girsa text lanes: keep.
- Merge: one repo, one version; semantic, regular or hybrid choice in every search.

## Setting up on another machine

    git clone https://github.com/SYKhayyat/ksav && git clone https://github.com/SYKhayyat/sefer
    mkdir -p ~/.cache/ksav-crew/pi && cp sefer/docs/crew/drive.py ~/.cache/ksav-crew/pi/
    git -C ksav worktree add ~/.cache/ksav-crew/w-kint work/kint
    cd ~/.cache/ksav-crew/w-kint/ksav/app && npm ci

The paths in `README.md` assume this layout; its `w-kmerge` is only the worktree that
holds the shared `node_modules` and cargo target, so `w-kint` serves there too. You
also need `free-pi-cli`, Chrome, and the toolchain in `CONTRIBUTING.md`.
