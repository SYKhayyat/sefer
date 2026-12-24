# Ksav design, version 3: pieces, kinds and groups

Rolling document, 2026-12-23. Follows `ksav-design.md` (v2) and the three dream
reports.

**How to read it.** Part 1 is what is still open: questions, suggestions,
alternatives. Part 2 is the whole idea, as the owner gave it. Anything found wrong
or risky is a **Note** directly under the thing it is about. A note never removes
part of the idea; it says what has to be solved for it to work.

**Status.** A design. The rules for kinds, groups and settings were tried in small
Typst files (§12). Nothing has been built in Ksav.

---

# Part 1. Open

## 1. Questions for the owner

My leaning is in brackets.

1. **Does `#ערוץ` become a group?** A stream today is a set of notes that share a
   look, numbering and place. That is a group with a place. [Yes: one idea and one
   panel. `#ערוץ` stays valid, so old files do not change.]
2. **What do we call it?** `קבוצה` (group) or `תגית` (tag)? "Tag" already means
   something else in the code: a command's brackets. [`קבוצה`]
3. **The word `מקור` has two jobs.** On a stream, `מקור:` means "hangs off this
   other stream". Elsewhere it means a source being quoted. If "sources" is the
   first group everyone makes, the two will collide. Rename the first to
   `תלוי_ב:`, and keep the old spelling working? [Yes]
4. **If you put a chapter in a group, are its notes in the group?** [For finding:
   yes, a box can show "the group and everything inside it". For looks: no, or
   tagging a chapter "sources" would shrink every note in it.]
5. **Can one note print in two places** because it is in two groups? [No. It prints
   once, where the higher group says. A list or index can mention it again.]
6. **In the basic UI, what should changing one note do?** [Change that one, then
   offer "all notes like this" quietly, without a dialog.]
7. **What should a new user see first?** [The page-like writing view, a ribbon,
   styles. No commands showing.]
8. **Name three things you tried to do in Ksav or Word and could not.** Still the
   best test we could have. The examples here are my guesses.

Settled: when a sefer says "sources 7pt" and a chapter says "notes 8pt", sources
stay 7pt, because a group is more specific than a kind. `כפה` in the chapter makes
them 8pt.

## 2. Suggestions

Things the idea makes possible that nobody asked for. Take or leave each.

- **Editions.** A group can be set not to print. "For the editor", "answers",
  "long version": one file, several printed seforim.
- **Groups that fill themselves.** "Every note that mentions רש״י", kept up to
  date. A saved search that can be used wherever a group can.
- **Save this look as…** Style one thing by hand, then turn that into a kind or a
  group in one step. Most people will meet kinds and groups this way.
- **Clean up by hand-made changes.** "14 notes were changed by hand. Make them
  match?" This is the usual mess in Word files, and "why" already knows the answer.
- **A coloured edge** in the editor for each group, so membership is visible
  without reading commands.
- **A command box.** One key, then type "sources smaller" or "go to next
  הגהה". It lists the same actions as the menus, so it also teaches them.
- **Ready-made groups** in the templates: מקורות, הגהות, לעורך.

## 3. Alternatives

| Alternative | For it | Why not, for now |
|---|---|---|
| **A. Only groups.** A kind is just a thing's main group. | One idea fewer. | Something must say that a table has cells and a note has a number. That is what a kind is. We would rebuild kinds under another name. |
| **B. Only kinds.** Sources are a kind of note; streams stay as they are. | Nearest to today's code. | One group could not hold a note and a quote together, which is the point of the idea. |
| **C. Groups for finding only;** looks come from kinds. | No conflicts between groups, ever. | "Make all my sources smaller" is the first thing anyone will want. |
| **D. General rules, like CSS:** "notes inside lists inside chapter 3". | Most powerful. | Hard to read, and hard to answer "why". A group is a rule with a name. If someone needs this, self-filling groups cover much of it. |
| **E. Only widen `#ערוץ`** to accept other things. | Smallest change. | A stream is about where notes print. A quote in the text does not print elsewhere, so most of its settings would mean nothing. |
| **F. Separate basic and power modes.** | Each can be tuned fully. | Two things to build, teach and keep equal, and people get stuck in one. |
| **G. Do nothing;** fix bugs and polish. | Real bugs exist, and polish is felt at once. | Each new thing touches about 17 files (dream A). The hand-kept lists cause many of the bugs. But this is the one to beat: every step in §11 must be useful alone. |

---

# Part 2. The idea

## 4. The model

1. **Everything is a piece.** A chapter, paragraph, list, item, table, cell, note,
   picture. Pieces go inside pieces, hang on pieces, and go into lists, without
   limit.
2. **A kind is what a piece is.** Each has one: note, quote, table. New kinds are
   made from old ones: "like this one, except…". What was not changed keeps
   following the original.
3. **A group is what a piece belongs with.** Anything can be put in a group, and in
   several. A group can hold different kinds together: notes, quotes, paragraphs,
   cells.
4. **You assign things to a kind, a group or one piece:** a look, a place, a box, a
   list, an action.
5. **A box** shows pieces on screen. **A region** puts them on paper.
6. **Any piece can say why** it looks the way it does.

"Like Emacs" here means that it is cohesive. A few ideas, each fully general, and
everything you see is made of them. It does not mean looking or feeling like Emacs.

The text of the document is the only truth. Pieces are a way of reading it, and
every action is an edit to it.

> **Note: is this OOP?** Objects, containment and inheritance, yes. Class trees, no:
> a kind copies an example instead of taking a position in a hierarchy. Actions are
> not owned by kinds, so a new kind gets all of them for free.

> **Note: kind or group? People will hesitate.** "Is הגהה a kind or a group?" Both
> can work. The UI should not ask. "Save this look as…" makes a kind when one piece
> type is involved. "Put in group" makes a group. Turning one into the other later
> must be a single action.

## 5. Groups

    #קבוצה("מקורות", גודל: 7pt, אזור: "מקורות")

    #הערה(קבוצה: "מקורות")[ברכות ב.]
    #הערה(קבוצה: ("מקורות", "לעורך"))[לבדוק]
    #שייך("מקורות")[ordinary text, or anything that takes no arguments]

What can be assigned to a group:

| Assign | Example |
|---|---|
| a look | all sources are 7pt |
| a place | its notes print in their own region |
| a box | show me everything in this group |
| a list | print an index of it, with page numbers |
| an action | select all, hide all, leave out of this printing |

- **A group can be inside a group:** ראשונים inside מקורות. It takes what it does
  not say from the group around it.
- **A kind can bring its group:** every הגהה is in "הגהות" without tagging each one.
- **Renaming** a group changes its declaration and every use, in one undo step.

> **Note: a place does not fit everything.** In the first try, a quote in the body
> was told to print in the sources region, because its group said so. The rule: a
> setting that does not fit a kind is skipped, and the panel says so ("place: not
> for quotes"). With that rule the try came out right.

> **Note: two groups can disagree.** The one higher in the list of groups wins, and
> "why" names it. The writer reorders by dragging. My first version of this rule
> was wrong with groups inside groups: adding a second group to a piece changed its
> size even though "sources" stood higher. The fix is to order groups as the writer
> sees them, each inner group directly under its outer one. Tried, and right.

> **Note: a misspelled group did nothing, silently.** A group should be usable
> before it is set up, so this cannot be an error. The groups list shows it as "not
> set up yet, used once", with the nearest existing name offered.

> **Note: tagged text can overlap.** Group A on words 1 to 5 and group B on words 3
> to 8 cannot be written as brackets inside brackets. The action splits the text and
> tags each part. To the writer it is still one group; in the text it is two
> brackets. A selection over several paragraphs can take one bracket around them.

> **Note: numbering.** A note has one number, from the group that gives it its
> place. Other groups can list it but not renumber it.

> **Note: `#ערך` is already this.** Marking a term for the topic index is putting
> it in a named group that prints a list. They should share the machinery, but not
> the list on screen: a sefer has a few groups and perhaps thousands of index terms.

> **Note: where the line stands.** `#ערוץ` can be written anywhere and applies to
> the whole sefer. `#הגדרות_…` applies from where it stands. Groups should follow
> `#ערוץ`, since a group is a fact about the sefer. The tries did not cover this.

## 6. Two depths of one app

People expect Word, so the first thing they meet should feel like Word. The power
is one step further in, in the same window and on the same text.

| | First depth | One step in |
|---|---|---|
| Writing | page-like view, no commands visible | the source text beside it |
| Looks | toolbar, list of styles | one panel: this one / this group / this chapter / the sefer, with "why" |
| Groups | right-click, "Put in group" | the groups list: order, look, place, box |
| New things | "Save this look as…" | "like this one, except…", or typed |
| Doing | buttons, menus, right-click | the command box, own keys |

A Word user should be able to write and print a whole sefer without meeting the
words "piece", "kind" or "group" unless they choose to.

**Rules**

- Both depths run the same actions and leave the same text.
- Nothing done at one depth is lost or locked at the other.
- There is no switch to flip. Each control has a way to "more".

The start of this exists. `views-builtin.ts` has a `writer` mode ("pageless rich
prose"), a `source` mode and a `preview`. A custom style is already applied to the
paragraph, as in Word.

> **Note: this is the biggest promise in the document.** "Like Word" is judged by
> small things: the caret, selection, undo, paste, Tab in a table. A deep model does
> not help if those are off. The writing view needs its own list of such things,
> tested against Word, before any group UI is built. I have not checked how it does
> today.

> **Note: a power user's file, opened by a Word user.** It must look like a normal
> document. Kinds appear as styles, groups as a small label, and code Ksav cannot
> read as one block that can be moved or deleted but not broken into.

> **Note: easy styling makes a mess.** Word files collect hundreds of one-off
> changes. "Only this one" is the right default for one click, but it makes the same
> mess. Hence the offer to apply to all, and the clean-up suggestion in §2.

> **Note: Word files.** Coming in, a Word style can become a kind, and direct
> formatting becomes a change on one piece. Going out, Word has no groups, so only
> their look survives. The export must say so.

All wording, menus and layout go through the one UI pass. Nothing visible gets
built from this section alone.

## 7. In use

**Sources in their own place.** Select a few notes, right-click, *Put in group*,
type "מקורות". In the groups list, set it to 7pt and to print in its own region.
Later, tag a quote in the body too. It becomes 7pt and stays where it is.

**A new kind.** Make one note red, then *Save this look as…* "הגהה". One line is
added:

    #let הגהה = סוג("הגהה", כמו: הערה, צבע: red)

`#הגהה[…]` now works wherever a note does, including in a list item, a cell or
another note. If notes later get smaller, so does this.

**One chapter differs.** In the panel choose *in this chapter*. The line is written
under the heading, so it moves with the chapter:

    #הגדרות("הערה", תחום: "פרק", גודל: 8pt)

**Why is this small?** *7pt, from group "מקורות".* Click, and you are there.

## 8. Random things in a list

An item accepts any piece: paragraphs, a table, a picture, another list, a note
with its own list. A kind only says what it **refuses**, and by default that is
nothing.

- **Loose text between items** is kept and shown, with an offer to make it an item.
- **The writer's own Typst** is one closed block. It can be moved, copied, deleted
  and put in a group.
- **Half-typed text** is a piece marked unfinished. It does not disturb its
  neighbours.
- **A real impossibility**, like a page break inside a table, is refused in one
  sentence. This stays measured from Typst, as `containers.rs` does now.

> **Note: Ksav breaks this today.** The one-click offer to rewrite a list in
> argument form deletes the text between its items. Reproduced and filed as #487,
> not fixed here.

## 9. The settings rule

For one property of one piece, take the first answer:

1. a setting marked `כפה`, widest first;
2. the piece itself;
3. its groups, in list order, each followed by the groups around it;
4. its kind, then the kind that is like, and so on;
5. what Ksav ships with.

Within one group or kind, the nearest place wins: the item, the chapter, the outer
chapter, the sefer. After those comes the kind's own definition. A setting that does
not fit the kind is skipped at every step.

`תחום` (scope) is `"פרק"` for the section the line stands in, or `"כאן"` for the
innermost piece. With no `תחום`, `#הגדרות_…` means what it means today, so old
files print the same.

> **Note: can anyone hold this in their head?** In one sentence: *the more specific
> one wins, and `כפה` turns that around.* If a real case needs more explaining than
> that, change the rule, not the explanation. "Why" is there for the rest.

> **Note: look and arrangement.** Size can differ on each piece. Columns and
> numbering style belong to the whole set, so they are not offered on one piece.
> `_cfg_split` already draws this line.

> **Note: speed is not settled.** Each piece has to ask which settings apply to it.
> In a bare test of 10,000 short pieces, plain text took about 3 seconds, and
> opening a scope and reading it on every piece took about 10. The computer was busy,
> so take these as rough. The full rule with kinds and groups was not timed at that
> size. Time it on a real sefer in step 2, before more is built on it.

## 10. In the code

**One kind table.** Generated, and checked like `facts.gen.json`.

    Kind {
      he, en,
      like:     Option<KindId>,
      slots:    [Slot { name, refuses }],   // none, one, or several
      hangs:    None | OnText | OnKind,
      settings: [Setting { name, type, default, look | arrangement }],
      groups:   [GroupId],                  // groups it brings
      prints:   bool,                       // false for declarations
      collects: Option<Query>,              // "print the sources here"
      bodies:   { typst, latex, context },  // missing: use `like`'s
    }

What can be measured is measured from the prelude. The rest is written once, on the
command's row in `commands.rs`. It replaces `note-rules.json`, `Role` and the app's
hand-kept lists.

**One group table,** per document.

    Group { name, within: Option<GroupId>, order, settings, place, declared: bool }

`_ch_st` (streams) and the endnote streams become rows in it.

**One tree for editing.**

    Piece {
      kind, groups, span, args,
      slots:  [Span + children],
      parent: Option<(PieceId, slot)>,      // sits inside
      host:   Option<PieceId>,              // hangs on
      state:  Whole | Unfinished | Closed(reason),
    }

Built from Typst's incremental tree, which `noteindex.rs` already keeps. It replaces
`docnodes` and the note index, and lives where `kindex.rs` is. A chapter is a piece:
its heading and everything up to the next one of its level. The typed model used for
printing stays separate, because it may refuse text and the editing tree may not.

**One query,** for boxes, regions, lists, self-filling groups and "select all":

    Query { kind, group, within, hangs_on, contains_text }

`Scope` in `views.ts` is close to this already.

**One set of actions.**

    Action {
      id, name,
      depth:   first | further,               // where the UI shows it
      allowed(pieces, tables) -> Ok | Refusal,
      edit(pieces, tables)    -> TextEdit,
    }

Actions know slots, groups and settings, never command names. The app, Emacs, the
CLI and the command box all call these. Moving a piece moves its exact text, so
nothing on it is lost (#485).

**One settings rule, in two places.** The prelude needs it so a file prints with
Typst alone. Rust needs it for the panel, "why" and TeX.

> **Note: two copies of a rule drift.** `model/heading.rs` is already a second copy,
> for headings only. Both must return the value and who said so, and a test compares
> them over the corpus and generated files. That test comes before the second family
> is moved over.

> **Note: declared kinds.** `סוג(…)` returns a function that calls its original and
> passes on where it came from. So a file with its own kinds prints with Typst alone,
> to any number of steps. For TeX, Rust works out the settings and uses the nearest
> original's body. The TeX part is untried.

> **Note: headings are styled differently inside Typst** (through a show rule). The
> tries used plain functions. Test a heading early.

> **Note: the kind table could become a dumping ground.** A field belongs in it only
> if some general action or the settings rule reads it.

## 11. Order of work

Each step is useful alone, and deletes what it replaces.

1. **Tree and kind table,** read-only. Compare with today's answers over the corpus,
   then remove the old readers.
2. **Settings rule and "why",** for notes, with the comparing test.
3. **Notes, all the way:** groups, `#ערוץ` as a group, new kinds, chapter settings,
   safe move, a box, all three engines.
4. **Groups across kinds:** quotes and paragraphs join the same groups.
5. **General actions,** replacing the ones for lists, tables and headings.
6. **The other kinds,** one family at a time.

The writing view's Word checklist (§6) runs beside this and does not wait for it.

**Proof for step 3:** margin notes made only by declaring them, and today's
"מקורות" stream printing the same page as a group. If either needs a special case,
the model is wrong and gets fixed there.

**Test for any new feature:**

1. Is it a piece, a kind, a group, a setting, an action, or a box/region?
2. Does the code name a particular kind? Then it belongs in the table.
3. Does it work three levels deep, inside a list item inside a note?
4. Can the writer ask why, and get a true answer?
5. Can a Word user ignore it?

## 12. What was tried

In plain Typst 0.14.2 (Ksav uses 0.15). Files beside this one:

- `ksav-design-v3-spike.typ`: kinds from kinds; settings for the sefer, a chapter,
  an item, one piece; `כפה`. 20 test pieces, all as expected.
- `ksav-design-v3-groups.typ`: groups on notes and quotes, several groups on one
  piece, a group inside a group, a kind that brings a group, chapter settings,
  `כפה`, an undeclared group. 15 test pieces. The first version showed the three
  problems noted in §5; the file has the fixes for two of them. The third, saying
  that a group is not set up, is for the UI.

Not tried: TeX, headings, groups declared after they are used, a real sefer, and
anything on screen.
