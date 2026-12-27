---
name: crate-domain-i18n
description: Use when touching crates/domain_i18n or adding or changing any text the player reads - Msg, Locale, fill, the translation files (TOML), German and English wording, the language switch. Symptoms - untranslated or hard-coded text in the window, a placeholder showing as {0}, adding a language, boxes instead of umlauts.
paths:
  - "crates/domain_i18n/**"
---

# crate-domain-i18n (`domain_i18n`)

Every text the window shows, in every supported language. Depends on `serde` and `toml`.

| Path | Responsibility |
|---|---|
| `crates/domain_i18n/i18n/` | **The wording.** One folder per area (`menu`, `setup`, `saves`, `achievements`, `opening`, `hud`, `census`, `inspector`, `fast_forward`, `creator`, `formats`), in each one file per language (`en.toml`, `de.toml`, `fr.toml`, `es.toml`, `it.toml`, `pt.toml`, `nl.toml`, `sv.toml`, `pl.toml`, `uk.toml`). |
| `crates/domain_i18n/src/messages.rs` | **The names.** `messages!` lists the `Msg` variants per area and builds `Msg`, `Msg::ALL`, `Msg::name`, `Msg::area` and the list of embedded files. |
| `crates/domain_i18n/src/catalog.rs` | Reads the embedded files once into a `Catalog`; `key` (variant -> `snake_case`). |
| `crates/domain_i18n/src/date.rs` | `DateTime` (stored as `2026-12-23T18:04:11`), `format(pattern)`, `localized(locale)`. |
| `crates/domain_i18n/src/size.rs` | `size(bytes, locale)`: a file size as a person reads it. |
| `crates/domain_i18n/src/lib.rs` | `Locale` (`En`, `De`, `Fr`, `Es`, `It`, `Pt`, `Nl`, `Sv`, `Pl`, `Uk`; `ALL`, `code`, `from_code`, `from_tag` (a tag of the operating system such as `de-DE`), `name` - the language's own name for itself), `Msg::text`, `Msg::with`, `fill`, `problems`. |

This is the same pattern as the sibling Rust projects: typed keys in code, text in TOML,
embedded with `include_str!`, completeness enforced by a test.

## A file

```toml
# crates/domain_i18n/i18n/menu/de.toml
new_experiment = "Neues Experiment"
version = "Version {0}"
```

The key is the variant name in `snake_case` (`NewExperiment` -> `new_experiment`; a run of
capitals stays together: `HeadingNE` -> `heading_ne`). Flat `key = "text"` lines only.

## Using a text

```rust
Msg::Quit.text(locale)                                  // fixed text
Msg::HudLast.with(locale, &[&survivors, &population])   // "{0} of {1} survived"
```

Placeholders are `{0}`, `{1}`, ... and are filled by position. A placeholder without an
argument stays visible on screen, so a mistake is seen instead of swallowed.

## Rules

- **No text literal for the player outside this crate.** `game_app` builds every string from
  a `Msg`. Exceptions: numbers, symbols (`<`, `>`, `x`, arrows), names the player typed, and
  the command line (`--help`, `--headless` output are English only - see
  `docs/concept/12-open-questions.md`).
- **Wording changes touch only TOML files.** No Rust change, no new test needed - but run
  `cargo test -p domain_i18n` (and `-p game_app`: some tests assert exact wording).
- **The files are embedded at build time.** Nothing is read from disk at run time, so the
  crate stays pure. A changed file needs a rebuild.
- **Vocabulary is fixed** in `docs/concept/02-glossary.md`, German terms included
  (Kinderstube, Zuflucht, Barriere, Bremszone, ...). Use them identically everywhere.
- The tests enforce: every file parses; every `Msg` has an entry in every language; no entry
  is left over (a misspelt key fails); texts are not empty; all languages use the same
  placeholders; every language has the same number of keys in every area
  (`every_language_has_the_same_number_of_keys_in_every_area`); every language is actually
  translated. Do not weaken them to add a text quickly.
- `game_app` may hold no words of its own (`crates/arch_tests/src/texts.rs`); an error is
  told by a `Msg` per named cause (`fault_*` in `saves`), not by its own wording.
- A text without an entry would show its variant name (`Quit`) instead of crashing;
  `problems()` lists such slips. The tests keep both from happening in a build.
- This crate knows no other crate. Mapping a domain value to its text (`HabitatId` ->
  `Msg::HabitatTheWall`, `HabitatFlaw` -> `Msg::FlawThin`) happens in `game_app`.
- Changing a `Msg` variant name is free (it is not saved) but renames its key. `Locale`
  variant names are saved in the settings file: add, never rename.

## Dates

`formats/<language>.toml` holds `date_time`, a pattern instead of a sentence: `Y` year, `m`
month, `d` day, `H` hour (24), `i` minute, `s` second, each with leading zeros; a repeated
letter (`hh:ii`) counts once; everything else is copied. German `d.m.Y H:i`, English (UK)
`d/m/Y H:i`. `DateTime::localized(locale)` applies it. The crate never reads a clock: the
moment is handed in (`game_app` takes it when an achievement is unlocked).

`size(bytes, locale)` writes a file size (`18.6 kB`, German `18,6 kB`) with the units and
the decimal sign from the same folder.

## Adding a text

1. The variant in `messages.rs`, in the list of its area.
2. Its key in the file of **every** language in that area's folder (ten files).
3. Use it through `Msg::X.text(locale)` or `.with(locale, &[...])`.
4. Assert the wording where it matters (see the tests in `crates/game_app/src/texts.rs`).

## Adding an area

A new line `"name" => [ ... ];` in `messages.rs` and a folder `i18n/name/` with one file per
language. The macro embeds the files by that folder name; a missing file fails the build.

## Adding a language

1. The variant in `Locale` (and in `ALL`, `code`, `name`).
2. A `source!` line for it in the `SOURCES` list of the `messages!` macro.
3. `<code>.toml` in every area folder, with the same keys and placeholders as `en.toml`.
4. Its flag `assets/flags/<code>.png` (96 x 64; the settings list loads it by the code).
5. The font check below; a language the design's fonts cannot write goes into
   `theme::is_wide`.

The build and the tests then list everything that is missing. The language is chosen from a
list in the settings (`Row::Languages`); there is no "next language" any more.

## Fonts

Bevy's built-in font has no umlauts. The window uses the design's two fonts from
`assets/fonts` (`Fonts` in `crates/game_app/src/plugins/theme.rs`). They have no arrow
characters: never put an arrow into a text. Fredoka has no Cyrillic and lacks Polish
letters, so `theme::is_wide` names the languages (Ukrainian, Polish) that are set in Nunito
instead - the second set in `Fonts` - and the names of the languages are always in Nunito
(`KeepFont`). A new language needs a check that one of the two sets covers it.
