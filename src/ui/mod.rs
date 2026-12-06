//! UI: palette panel, app title, theme.

pub mod theme;

use crate::data::BRUSHES;
use crate::types::BrushCategory;
use crate::ui::theme as t;
use rune::{Color, El, col, el, row, text};

pub fn title() -> El {
    text("BATTLE DRAW")
        .key("title")
        .font(rune::TextStyle::new(t::TITLE_SIZE, 700.0).tracking(2.0))
        .color(Color {
            r: 0.95,
            g: 0.95,
            b: 1.0,
            a: 1.0,
        })
}

pub fn palette_panel(selected: usize, tab: usize) -> El {
    let cats = [
        BrushCategory::Army,
        BrushCategory::Animals,
        BrushCategory::Mythical,
        BrushCategory::Terrain,
    ];
    let cat = cats[tab % 4];
    let mut col_panel = col()
        .key("palette")
        .w(t::PANEL_W)
        .h_full()
        .padding(t::PANEL_PADDING)
        .gap(6.0)
        .absolute(0.0, 0.0)
        .fill(Color {
            r: 0.10,
            g: 0.11,
            b: 0.15,
            a: 0.92,
        });
    // tabs
    let mut tabs = row().key("tabs").w_full().gap(4.0);
    for (i, c) in cats.iter().enumerate() {
        let name = match c {
            BrushCategory::Army => "Army",
            BrushCategory::Animals => "Animals",
            BrushCategory::Mythical => "Mythical",
            BrushCategory::Terrain => "Terrain",
        };
        tabs = tabs.child(
            el().key(format!("tab-{i}"))
                .role("tab")
                .label(name)
                .grow(1.0)
                .h(24.0)
                .center()
                .radius(6.0)
                .fill(if i == tab {
                    Color {
                        r: 0.25,
                        g: 0.28,
                        b: 0.4,
                        a: 1.0,
                    }
                } else {
                    Color {
                        r: 0.15,
                        g: 0.16,
                        b: 0.22,
                        a: 1.0,
                    }
                })
                .child(
                    text(name)
                        .key("lbl")
                        .font(rune::TextStyle::new(9.0, 600.0))
                        .color(Color {
                            r: 0.9,
                            g: 0.9,
                            b: 0.95,
                            a: 1.0,
                        }),
                ),
        );
    }
    col_panel = col_panel.child(tabs);
    // brushes
    let mut list = col().key("brushes").w_full().gap(t::BRUSH_GAP);
    for br in BRUSHES.iter().filter(|b| b.category == cat) {
        let sel = br.id.0 as usize == selected;
        let (r, g, bb) = br.color;
        list = list.child(
            row()
                .key(format!("brush-{}", br.id.0))
                .w_full()
                .gap(6.0)
                .center_y()
                .child(
                    el().key("chip")
                        .size(t::BRUSH_CHIP, t::BRUSH_CHIP)
                        .radius(t::BRUSH_CHIP / 2.0)
                        .fill(Color {
                            r,
                            g,
                            b: bb,
                            a: 1.0,
                        })
                        .border(
                            if sel { 2.0 } else { 1.0 },
                            Color {
                                r: 1.0,
                                g: 1.0,
                                b: 1.0,
                                a: if sel { 0.9 } else { 0.2 },
                            },
                        ),
                )
                .child(
                    text(br.name)
                        .key("name")
                        .font(rune::TextStyle::new(t::LABEL_SIZE, 500.0))
                        .color(Color {
                            r: 0.9,
                            g: 0.9,
                            b: 0.95,
                            a: 1.0,
                        }),
                ),
        );
    }
    col_panel = col_panel.child(list);
    // start button
    col_panel = col_panel.child(
        el().key("start")
            .role("button")
            .label("Start")
            .w_full()
            .h(t::START_BTN_H)
            .center()
            .radius(8.0)
            .fill(Color {
                r: 0.85,
                g: 0.2,
                b: 0.2,
                a: 1.0,
            })
            .child(
                text("START")
                    .key("lbl")
                    .font(rune::TextStyle::new(t::BUTTON_SIZE, 700.0).tracking(2.0))
                    .color(Color {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: 1.0,
                    }),
            ),
    );
    col_panel
}

pub fn stub_screen(label: &'static str) -> El {
    col().key("stub").w_full().h_full().center().child(
        text(label)
            .key("lbl")
            .font(rune::TextStyle::new(20.0, 600.0))
            .color(Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            }),
    )
}
