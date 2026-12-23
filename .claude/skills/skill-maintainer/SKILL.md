---
name: skill-maintainer
description: Keep CLAUDE.md, the skills, the agents and the concept docs in sync with the code. Use at the end of every substantive job, and whenever commands, crate layout, conventions, settings or hard-won lessons change. Trigger on "wrap up", "update the skills", "keep docs in sync", or before declaring a task finished.
---

# Skill maintainer

Docs rot silently. Every job leaves `CLAUDE.md`, `.claude/` and `docs/concept/` matching what
the code now does.

## Checklist

1. **Inventory what changed.** New or renamed crates, files, commands, CLI flags, settings,
   defaults, lint decisions, Bevy API findings, gotchas.
2. **Find the documents that describe it.**
   - a crate's behaviour or invariants -> its `crate-*` skill
   - a rule of the game -> the concept file for that area, and its status marker
     (`[planned Mn]` -> `[built]`)
   - a term -> `docs/concept/02-glossary.md` and the `project-concepts` skill
   - a new crate, font, picture, sound or tool -> `CREDITS.md` and the credits screen (the
     `credits` skill)
   - a colour, widget, layout or asset -> the `game-graphics` skill, `docs/design/bevy-guide.md`
   - a command or gate -> `CLAUDE.md`, `README.md`, the `rust-foundations` skill
   - a milestone finished -> `docs/concept/11-roadmap.md`
   - an open question decided -> remove it from `docs/concept/12-open-questions.md` and write
     the decision where it belongs
3. **Update precisely.** Fix the specific lines; match the existing tone. Document only what
   the code actually does - no aspirations in present tense.
4. **Run `cargo test -p arch_tests`.** It fails on quoted paths that no longer exist and on
   crates without a skill.
5. **New capability, new surface.** A new crate needs a skill (the test insists). A new
   reusable workflow may deserve a skill; a new review concern belongs in the
   `quality-assurance` agent.
6. **Consistency.** Skill `name` equals its directory; the crate table in `CLAUDE.md` and in
   `project-concepts` lists every crate; no contradictions between files.

## Done when

Every document describes the current code, `cargo test -p arch_tests` is green, and - if
nothing needed changing - you said so explicitly instead of skipping the check.
