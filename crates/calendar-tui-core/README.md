# calendar-tui-core

calendar-tui's calendar, without a terminal: what the calendar is, and how it moves. The
binary (`calendar-tui`) reads the config, draws it, and turns keys into the moves here.

May depend on: no workspace crate; restricted libraries: none
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `date` | the first day of a week, the years the calendar reaches (-9998 to 9998), month lengths, how long until the date can change |
| `grid` | a month as weeks of days, padded with the neighbouring months' days; a year's twelve; ISO week numbers |
| `navigation` | month or year mode, the year and month shown, the focused month, the selected day; "today" is always given |
| `clock` | the `Clock` port the date comes from: `SystemClock`, and `ManualClock` for tests |

Nothing here reads the clock, a file or the environment except `SystemClock`.
