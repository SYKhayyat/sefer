# Accessibility in Girsa

Girsa is a local reading window for Hebrew seforim. This page is a plain
statement of what it does for readers who need it, and of what it does not do.
It is a description, not a certification: the project does not claim a
conformance level, because no audit against one has been run.

## What the reader can set

Every adjustment is a window setting in Settings (`Ctrl+,`), stored with the
reader's own layer. There is no floating overlay and none is planned — an
overlay filters a page that is already hard to use, while these are the
window's own styles (review K1, anti-pattern L11).

| Setting | What it changes |
| --- | --- |
| **Theme** | Follow the system, light, or dark. Dark is the default. |
| **Paper** | Follow the theme, or a light, sepia or night tint for text and scans. |
| **Contrast** | High contrast darkens the page and strengthens every ink colour at once, in every panel. |
| **Motion** | *Stop animations* removes every window animation and smooth scroll, independently of the system setting. The stylesheet also honours `prefers-reduced-motion: reduce`. |
| **Size** | Reading size and mefarshim size, separately, from 60% to 250%. |
| **Font** | Hebrew and Latin families chosen separately, from the families installed on the machine; any family name can be typed. |
| **Leading and width** | Line height and column measure, with four width presets (narrow, standard, wide, unlimited). |
| **Pointing and addresses** | Nikud and te'amim can be shown or hidden, and segment addresses can be printed in the margin. |
| **Reading ruler** | A band that follows the pointer and dims everything outside the current line, toggled with `Alt+R`. |

## Keyboard and focus

Every action has a keyboard shortcut, and the shortcuts can be rebound. They are
listed in [shortcuts.md](shortcuts.md), generated from the source so the card
cannot fall behind. Panels close with Escape and their close button is labelled;
dialogs carry `role="dialog"` and a name. The first-run screen and the reading
area are named landmarks with headings.

## Known limits

- **A scan is a photograph.** The page image itself cannot be read by a screen
  reader. Where the page has been read, its text is shown beside the image and
  can be copied; where it has not, the window says so rather than inventing
  words.
- **OCR text is a machine reading.** It can be wrong, and the project's own
  measurement of its worst case is stated beside the proof status of a scan. It
  is a floor, not a guarantee — check a word against the image.
- **The interface speaks Hebrew and English.** The seforim themselves are in
  their own language and script.
- **A mixed Hebrew and English title** keeps its direction as written; the
  direction of a name is never decided by the window's own language.

## Reporting a problem

The page menu's *Report a problem* writes a local text file with the sefer, the
place and the passage in front of you, which can be sent with a bug report. No
telemetry leaves the machine.
