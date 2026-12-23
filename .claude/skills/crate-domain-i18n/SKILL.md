---
name: crate-domain-i18n
description: Use when touching crates/domain_i18n or adding or changing any text the player reads - Msg, Locale, fill, the translation table, German and English wording, the language switch. Symptoms - untranslated or hard-coded text in the window, a placeholder showing as {0}, adding a language, boxes instead of umlauts.
paths:
  - "crates/domain_i18n/**"
---

# crate-domain-i18n (`domain_i18n`)

Every text the window shows, in every supported language. Depends only on `serde`.

| File | Responsibility |
|---|---|
| `crates/domain_i18n/src/lib.rs` | `Locale` (`En`, `De`; `code`, `from_code`, `name`, `next`), `fill`, `Msg::with`, the tests. |
| `crates/domain_i18n/src/messages.rs` | The table: one line per text, `Name => "English", "Deutsch";`. The `messages!` macro builds `Msg`, `Msg::ALL` and `Msg::text`. |

## Using a text

```rust
Msg::Quit.text(locale)                                  // fixed text
Msg::HudLast.with(locale, &[&survivors, &population])   // "{0} of {1} survived"
```

Placeholders are `{0}`, `{1}`, ... and are filled by position. A placeholder without an
argument stays visible on screen, so a mistake is seen instead of swallowed.

## Rules

- **No text literal for the player outside this crate.** `game_app` builds every string from
  a `Msg`. Exceptions: numbers, symbols (`<`, `>`, `x`), names the player typed, and the
  command line (`--help`, `--headless` output are English only - see
  `docs/concept/12-open-questions.md`).
- **Vocabulary is fixed** in `docs/concept/02-glossary.md`, German terms included
  (Kinderstube, Zuflucht, Barriere, Bremszone, ...). Use them identically everywhere.
- The tests enforce: every `Msg` has a non-empty text in every `Locale`; all locales use the
  same placeholders; German is actually translated. Do not weaken them to add a text quickly.
- This crate knows no other crate. Mapping a domain value to its text (`HabitatId` ->
  `Msg::HabitatTheWall`, `HabitatFlaw` -> `Msg::FlawThin`) happens in `game_app`.
- Changing a `Msg` variant name is free (it is not saved). `Locale` variant names are saved
  in the settings file: add, never rename.

## Adding a text

1. One line in `messages.rs`, in the section it belongs to, both languages.
2. Use it through `Msg::X.text(locale)` or `.with(locale, &[...])`.
3. Assert the wording where it matters (see the tests in `crates/game_app/src/texts.rs`).

## Adding a language

Add the variant to `Locale` (and to `ALL`, `code`, `name`, `next`), add a column to the
`messages!` macro and to every line of the table. The compiler and the tests then list
everything that is missing.

## Fonts

Bevy's built-in font has no umlauts. The window uses the system's monospace font
(`font` in `crates/game_app/src/plugins/mod.rs`, Bevy feature `system_font_discovery`).
A language with another script needs a check that the system font covers it.
