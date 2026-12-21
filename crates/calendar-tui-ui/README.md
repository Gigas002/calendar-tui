# calendar-tui-ui

calendar-tui's terminal design system, on `ratatui`: the look and the reusable pieces.
**No calendar logic**: it depends on no workspace crate, and every piece takes plain
values (a number, a line of text, a few flags), so it is tested on its own. The binary
(`calendar-tui`) builds its widgets and screens from it.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

Three levels, each built only from those below it (docs/ARCHITECTURE.md §4.1):

| Level | Module | What |
| ----- | ------ | ---- |
| tokens | `tokens::color` | `Rgba`: `#RRGGBB` or `#RRGGBBAA`, an alpha of 0 leaving the terminal's color |
| | `tokens::palette` | `Palette`: a color per role (background, today, weekend, ...) and the styles built from them; its default is the dark theme |
| atoms | `atoms::day` | a day's number, styled by what it is: today, selected, a weekend, another month's |
| | `atoms::week_number` | an ISO week number, dimmed |
| | `atoms::help_line` | the keys and what they do |
| molecules | `molecules::panel` | a bordered box with a title, or an open one where lines are short |
| | `molecules::columns` | a grid row's week-number column and seven day columns |
| | `molecules::day_grid` | weeks of days, large (a month) or small (a year's mini month) |

Paths name the level (`calendar_tui_ui::atoms::day::Day`); the crate root re-exports nothing.
