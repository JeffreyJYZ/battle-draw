//! Battle Draw editor.

use rune::{AppSpec, Cx, El, col};

mod budget;
mod data;
mod editor;
mod types;
mod ui;

const W: f32 = 1280.0;
const H: f32 = 720.0;

fn view(s: &editor::EditorState, cx: &mut Cx<editor::EditorState>) -> El {
    let mut root = col().key("root").w_full().h_full();
    root = root.child(editor::view(s, cx));
    root = root.child(ui::palette_panel(s.selected_brush, s.tab_index));
    root = root.child(ui::title());
    root
}

fn main() {
    rune::run(AppSpec::<editor::EditorState> {
        poll: None,
        on_key: Some(editor::on_key),
        ..AppSpec::new("Battle Draw", (W, H), editor::EditorState::new, view)
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn sanity() {
        assert_eq!(2 + 2, 4);
    }
}
