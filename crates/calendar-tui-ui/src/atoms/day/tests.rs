use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

use super::{Day, Look};
use crate::tokens::palette::Palette;

fn day(look: Look) -> Day {
    Day { number: 18, look }
}

const IN_MONTH: Look = Look {
    today: false,
    in_month: true,
    selected: false,
    weekend: false,
};

#[test]
fn today_wins_over_the_neighbouring_month() {
    let p = Palette::default();
    let style = day(Look {
        today: true,
        in_month: false,
        ..IN_MONTH
    })
    .style(&p, false);
    assert!(style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(style.fg, Some(p.today.to_color()));
}

#[test]
fn today_is_underlined_only_when_large() {
    let p = Palette::default();
    let today = day(Look {
        today: true,
        ..IN_MONTH
    });
    assert!(
        today
            .style(&p, true)
            .add_modifier
            .contains(Modifier::UNDERLINED)
    );
    assert!(
        !today
            .style(&p, false)
            .add_modifier
            .contains(Modifier::UNDERLINED)
    );
}

/// Space selects today by default, but today's style took precedence over the selection,
/// so nothing looked selected until the selection moved off today.
#[test]
fn a_selected_today_keeps_its_color_and_is_reversed() {
    let p = Palette::default();
    let style = day(Look {
        today: true,
        selected: true,
        ..IN_MONTH
    })
    .style(&p, true);
    assert!(style.add_modifier.contains(Modifier::REVERSED));
    assert_eq!(style.fg, Some(p.today.to_color()));
}

#[test]
fn neighbouring_days_selection_and_weekends() {
    let p = Palette::default();
    let other = day(Look {
        in_month: false,
        selected: true,
        ..IN_MONTH
    })
    .style(&p, true);
    assert_eq!(other.fg, Some(p.other_month.to_color()));
    assert!(
        !other.add_modifier.contains(Modifier::REVERSED),
        "only days of the month select"
    );
    let selected = day(Look {
        selected: true,
        weekend: true,
        ..IN_MONTH
    })
    .style(&p, true);
    assert_eq!(selected.fg, Some(p.selected.to_color()));
    assert!(selected.add_modifier.contains(Modifier::REVERSED));
    let weekend = day(Look {
        weekend: true,
        ..IN_MONTH
    })
    .style(&p, true);
    assert_eq!(weekend.fg, Some(p.weekend.to_color()));
    assert_eq!(day(IN_MONTH).style(&p, true), p.text());
}

#[test]
fn renders_the_number_centred() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
    day(IN_MONTH).render(&Palette::default(), true, buf.area, &mut buf);
    let text: String = buf.content().iter().map(|c| c.symbol()).collect();
    assert_eq!(text, "  18  ");
}
