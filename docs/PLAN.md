# Plan: calendar-tui

## Goal

Bring calendar-tui onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md)
(§0, "Migration pending") without changing anything a user sees: the same keys, the same
screens cell for cell, the same config, theme, flags and exit codes. Done when §0 lists no
pending item and `scripts/gates.sh`, with the `crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- The loop keeps drawing only on a key, a resize or a new date, sleeping until midnight in
  between: the template's 30-frames-a-second loop would bring back the idle redraws an
  earlier release removed. Its ports are a wall clock (the local date and time) and a key
  source.
- The navigation state takes "today" from the caller: the domain never reads the clock.
- `Settings` holds only what was resolved from the flags, config and theme; what's on
  screen is the calendar screen's state.
- The look's colors parse and live in `calendar-tui-ui` (`tokens/`); reading the theme file
  stays in the binary.

## Interface

Unchanged: [README.md](../README.md).

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libcalendar-tui | `date/` | Week starts, the navigable year range, month lengths, when the date can next change |
| libcalendar-tui | `grid/` | A month's weeks of days (`MonthGrid`), a year's twelve, ISO week numbers |
| libcalendar-tui | `navigation/` | Which year and month are shown, focused and selected, and how keys move them; "today" given |
| libcalendar-tui | `clock/` | The `Clock` port (`SystemClock`, `ManualClock`) |
| calendar-tui-ui | `tokens/` | `Rgba` colors (`#RRGGBB[AA]`, transparency), the `Palette` of roles |
| calendar-tui-ui | `atoms/` | A day number, a week number, the key-hint line |
| calendar-tui-ui | `molecules/` | A titled panel; the week-number and day columns of a grid |
| calendar-tui | `cli/`, `config/`, `theme/`, `settings/`, `logger/`, `error/` | As today; `theme/` turns the file into a `Palette` |
| calendar-tui | `ui/` | The loop and its key source port (`Events`) |
| calendar-tui | `screens/calendar/` | State and keys; `view_model/` (month and year); `view/` |
| calendar-tui | `widgets/` | The month grid, a year view's mini month, the status box |
| calendar-tui | `app/` | Terminal setup and restore, the screen run in the loop |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

**Screens**: one, the calendar, in two modes (month, year) as today; sketches in the README.

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn | Every frame of 1944 scenarios (3 themes, week numbers on and off, 3 week starts, both modes, selection, 4 dates, 9 terminal sizes) captured before the refactor and compared after | Nothing ships until they're identical |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (7fd660e).
- [x] 1.2 `libcalendar-tui`: `date/`, `grid/`, `navigation/` (today given), `clock/`; the
      binary uses it; tests move with the code.
- [x] 1.3 `calendar-tui-ui`: tokens, atoms, molecules; `theme/` builds a `Palette`.
- [x] 1.4 The loop with its ports, `Settings` without screen state, `screens/calendar` as
      state + view model + view, `widgets/`; `render/`, `view/` removed. Done when the
      1944 frames are identical.
- [x] 1.5 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 7fd660e.
- 1.2 1232031: the binary reads `SystemClock` directly until step 1.4.
- 1.3: the old renderer draws with the `Palette`; the 1944 frames are identical. The
  atoms and molecules are used from step 1.4. 6ea7bf7 fixes the gates 2209fbf was
  committed with (rustfmt, an unused import): their exit status was lost in a pipe.
- 1.4: the 1944 frames are identical; run in a pseudo-terminal, every view and the
  selection answer their keys and `q` exits 0.
- 1.5: `scripts/gates.sh` passes with the `crates` gate; `stress.sh 20`: 20 x 4 binaries, no
  failures. Release builds are stripped (`[profile.release]`), as §10 asks; `deploy.yml`
  already stripped its binary, so the shipped one doesn't change.
