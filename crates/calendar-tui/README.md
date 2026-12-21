# calendar-tui

The `calendar-tui` binary: an interactive terminal calendar. It resolves the command line,
`config.toml` and the theme file into the settings once, then runs the calendar screen over
[calendar-tui-core](../calendar-tui-core/README.md), drawn with
[calendar-tui-ui](../calendar-tui-ui/README.md). How to use it is in the
[README](../../README.md).

May depend on: `calendar-tui-ui`, `calendar-tui-core`; restricted libraries: `clap`,
`ratatui`, `toml`, `tracing-subscriber` ([crates/README.md](../README.md)).

| Module | What |
| ------ | ---- |
| `cli` | The `clap` arguments |
| `config` | `config.toml` as written: every key optional, defaults from its getters |
| `theme` | The theme file, turned into the design system's palette |
| `settings` | The flags, the config and the theme resolved into what the calendar runs with |
| `logger` | Logging to stderr, problems only unless `RUST_LOG` says otherwise |
| `error` | What can go wrong, each error naming its input |
| `app` | Checks for a terminal, sets it up, runs the calendar screen and restores the terminal, also after a panic |
| `ui` | The loop: a screen takes keys and the date, from an injected clock and input source |
| `screens` | The calendar screen: its state and keys, a view model, a view |
| `widgets` | Calendar values turned into the design system's props and drawn |
| `testing` | Fakes for the ports, for tests |
