//! The city stats tooltip: resting the mouse on a village, town or city palace shows
//! the city's unemployment and four ratings, as the original does.

use osiris_formats::TextTable;
use osiris_render::Renderer;
use osiris_sim::palace::CityStats;
use osiris_ui::{font, panel};

/// Text group with the original's tooltip strings; the five city stats are items
/// 135 to 139 (Unemployment, Culture rating, Prosperity rating, Monument rating,
/// Kingdom rating).
const TOOLTIPS: usize = 68;
const FIRST: usize = 135;
const WIDTH: f32 = 220.0;
const LINE_HEIGHT: f32 = 14.0;
const MARGIN: f32 = 5.0;
const VALUE_X: f32 = 180.0;

/// The tooltip's five rows, label and value, in the original's order.
pub fn rows(stats: &CityStats, text: &TextTable) -> [(String, String); 5] {
    let label = |i: usize| text.get(TOOLTIPS, FIRST + i).unwrap_or("").to_owned();
    [
        (label(0), format!("{}%", stats.unemployment)),
        (label(1), stats.culture.to_string()),
        (label(2), stats.prosperity.to_string()),
        (label(3), stats.monument.to_string()),
        (label(4), stats.kingdom.to_string()),
    ]
}

/// Where the box goes beside the mouse, as the original places it: to the right of a
/// mouse near the left edge, otherwise to the left, and below unless it would run off
/// the bottom of the screen.
pub fn place(mouse: [f32; 2], screen: [f32; 2], rows: usize) -> [f32; 4] {
    let h = rows as f32 * LINE_HEIGHT + 10.0;
    let x = if mouse[0] < 240.0 { mouse[0] + 20.0 } else { mouse[0] - 240.0 };
    let y = if mouse[1] < 200.0 {
        mouse[1] + 10.0
    } else if mouse[1] + h - 32.0 > screen[1] {
        screen[1] - h
    } else {
        mouse[1] - 32.0
    };
    [x, y, WIDTH, h]
}

/// Draws the box and its rows: the label at the left, the value at x 180 of the box.
pub fn draw(r: &mut Renderer, rect: [f32; 4], rows: &[(String, String)]) {
    let [x, y, w, h] = rect;
    panel::tooltip_box(r, x, y, w, h);
    for (i, (label, value)) in rows.iter().enumerate() {
        let row_y = y + MARGIN + LINE_HEIGHT * i as f32;
        font::draw_tooltip_text(r, label, x + MARGIN, row_y);
        font::draw_tooltip_text(r, value, x + VALUE_X, row_y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats() -> CityStats {
        CityStats { unemployment: 7, culture: 21, prosperity: 34, monument: 5, kingdom: 48 }
    }

    fn table() -> TextTable {
        let mut text = TextTable::default();
        text.set_group(TOOLTIPS, (0..140).map(|i| format!("label {i}")).collect());
        text
    }

    #[test]
    fn rows_read_group_68() {
        assert_eq!(
            rows(&stats(), &table()),
            [
                ("label 135".to_owned(), "7%".to_owned()),
                ("label 136".to_owned(), "21".to_owned()),
                ("label 137".to_owned(), "34".to_owned()),
                ("label 138".to_owned(), "5".to_owned()),
                ("label 139".to_owned(), "48".to_owned()),
            ]
        );
    }

    #[test]
    fn rows_without_text_stay_empty() {
        let rows = rows(&stats(), &TextTable::default());
        assert!(rows.iter().all(|(label, _)| label.is_empty()));
        assert_eq!(rows.map(|(_, value)| value), ["7%", "21", "34", "5", "48"]);
    }

    #[test]
    fn place_right_of_a_mouse_near_the_left_edge() {
        assert_eq!(place([100.0, 300.0], [1024.0, 768.0], 5), [120.0, 268.0, 220.0, 80.0]);
    }

    #[test]
    fn place_left_of_a_mouse_on_the_right() {
        assert_eq!(place([800.0, 100.0], [1024.0, 768.0], 5), [560.0, 110.0, 220.0, 80.0]);
    }
}
