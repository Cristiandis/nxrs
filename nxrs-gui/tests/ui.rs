//! Tests of the input handling and layout, which run on any computer.

use nxrs_gui::*;

/// Remembers the text that was drawn. Every character is half as wide as the
/// font size.
struct Recorder {
    clip: Rect,
    texts: Vec<(String, i32, i32, i32)>,
}

impl DrawTarget for Recorder {
    fn clip(&self) -> Rect {
        self.clip
    }
    fn set_clip(&mut self, clip: Rect) {
        self.clip = clip;
    }
    fn text_width(&self, s: &str, size: u32) -> i32 {
        s.chars().count() as i32 * size as i32 / 2
    }
    fn round_rect(&mut self, _: Rect, _: i32, _: u32, _: u32) {}
    fn text(&mut self, s: &str, x: i32, mid: i32, size: u32, _: u32) {
        let w = self.text_width(s, size);
        self.texts.push((s.into(), x, mid, w));
    }
    fn image(&mut self, _: &Image, _: Rect) {}
}

fn draw(ui: &mut Ui) -> Vec<(String, i32, i32, i32)> {
    let mut target = Recorder {
        clip: Rect::new(0, 0, 1280, 720),
        texts: vec![],
    };
    ui.draw(&mut target, &DARK, 0);
    target.texts
}

fn find(ui: &mut Ui, text: &str) -> Option<(i32, i32)> {
    draw(ui)
        .into_iter()
        .find(|t| t.0 == text)
        .map(|t| (t.1, t.2))
}

fn ui(items: Vec<Item>) -> Ui {
    Ui::new("test", vec![Tab::new("tab", items)])
}

fn press(ui: &mut Ui, keys: &[Key]) -> Option<Event> {
    keys.iter().fold(None, |_, &key| ui.input(key))
}

use Key::{A, B, Down, Left, Right, Up};

#[test]
fn removing_the_focused_item_moves_the_focus() {
    for key in [Left, Right, Up, Down, A, B] {
        for keep in 0..3 {
            let mut ui = ui((1..=3).map(|id| Item::button(id, "x")).collect());
            press(&mut ui, &[A, Down, Down]);
            ui.tabs[0].items.truncate(keep);
            ui.input(key);
            draw(&mut ui);
        }
    }
    let mut ui = ui(vec![Item::button(1, "x"), Item::button(2, "x")]);
    press(&mut ui, &[A, Down]);
    ui.tabs[0].items.pop();
    assert_eq!(ui.input(A), Some(Event::Click(1)));
}

#[test]
fn removing_tabs_is_fine() {
    let mut ui = Ui::new("t", vec![Tab::new("a", vec![]), Tab::new("b", vec![])]);
    press(&mut ui, &[Down]);
    assert_eq!(ui.current_tab(), 1);
    ui.tabs.pop();
    press(&mut ui, &[A]);
    draw(&mut ui);
    assert_eq!(ui.current_tab(), 0);
    ui.tabs.clear();
    for key in [Left, Right, Up, Down, A, B] {
        ui.input(key);
        draw(&mut ui);
    }
    ui.touch(100, 130);
}

#[test]
fn changing_the_options_of_an_open_selector_is_fine() {
    let options: Vec<String> = (0..20).map(|i| i.to_string()).collect();
    let mut ui = ui(vec![Item::selector(5, "s", options, 19)]);
    press(&mut ui, &[A, A]);
    let Some(Item::Selector { options, .. }) = ui.item_mut(5) else {
        panic!()
    };
    options.truncate(3);
    draw(&mut ui);
    assert_eq!(ui.input(A), Some(Event::Select(5, 2)));

    press(&mut ui, &[A]);
    ui.tabs[0].items[0] = Item::button(1, "x");
    draw(&mut ui);
    assert!(!ui.popup_open());
}

#[test]
fn a_selector_without_options_does_not_open() {
    let mut ui = ui(vec![Item::selector(5, "s", [""; 0], 0)]);
    assert_eq!(press(&mut ui, &[A, A, A]), None);
    assert!(!ui.popup_open());
}

#[test]
fn dialogs_and_selectors_send_different_events() {
    let mut ui = ui(vec![Item::selector(5, "s", ["a", "b"], 0)]);
    assert_eq!(press(&mut ui, &[A, A, Down, A]), Some(Event::Select(5, 1)));
    ui.show_dialog(Dialog::new(5, "m", ["a", "b"]));
    assert_eq!(press(&mut ui, &[Right, A]), Some(Event::DialogButton(5, 1)));
    ui.show_dialog(Dialog::message(5, "m"));
    assert_eq!(ui.input(B), Some(Event::DialogClosed(5)));
    ui.show_dialog(Dialog::new(5, "m", [""; 0]));
    assert_eq!(ui.input(A), Some(Event::DialogClosed(5)));
}

#[test]
fn nothing_behind_a_popup_reacts() {
    let mut ui = ui(vec![Item::slider(1, "v", 0)]);
    assert_eq!(ui.item_index_at(600, 150), Some(0));
    ui.show_dialog(Dialog::message(0, "m"));
    assert_eq!(ui.item_index_at(600, 150), None);
    assert_eq!(ui.drag_slider(0, 1100), None);
    // Inside the panel, but not on a button.
    assert_eq!(ui.touch(640, 300), None);
    assert!(ui.popup_open());
    assert_eq!(ui.touch(5, 5), Some(Event::DialogClosed(0)));
}

#[test]
fn touch_finds_what_is_drawn() {
    let mut ui = ui(vec![
        Item::header("h"),
        Item::button(1, "one"),
        Item::button(2, "two"),
    ]);
    let (x, y) = find(&mut ui, "two").unwrap();
    assert_eq!(ui.touch(x, y), Some(Event::Click(2)));
    ui.show_dialog(Dialog::new(9, "m", ["no", "yes"]));
    let (x, y) = find(&mut ui, "yes").unwrap();
    assert_eq!(ui.touch(x, y), Some(Event::DialogButton(9, 1)));
}

#[test]
fn every_option_of_a_long_selector_can_be_touched() {
    let options: Vec<String> = (0..20).map(|i| format!("option {i}")).collect();
    let mut ui = ui(vec![Item::selector(5, "s", options, 0)]);
    press(&mut ui, &[A, A]);
    assert!(find(&mut ui, "option 19").is_none());
    for _ in 0..200 {
        ui.scroll_by(7);
    }
    let (x, y) = find(&mut ui, "option 19").unwrap();
    assert_eq!(ui.touch(x, y), Some(Event::Select(5, 19)));
}

#[test]
fn items_that_do_nothing_are_skipped() {
    let mut ui = ui(vec![
        Item::header("h"),
        Item::label("l"),
        Item::Spinner,
        Item::progress(1, "p", 0),
        Item::button(2, "b"),
    ]);
    assert_eq!(press(&mut ui, &[A, A]), Some(Event::Click(2)));
}

#[test]
fn only_one_radio_of_a_group_is_selected() {
    let mut ui = ui(vec![
        Item::radio(1, 0, "a", true),
        Item::radio(2, 0, "b", false),
        Item::radio(3, 1, "other group", true),
    ]);
    assert_eq!(press(&mut ui, &[A, Down, A]), Some(Event::Click(2)));
    let selected =
        [1, 2, 3].map(|id| matches!(ui.item(id), Some(Item::Radio { selected: true, .. })));
    assert_eq!(selected, [false, true, true]);
}

#[test]
fn long_text_stays_inside_the_column() {
    let long =
        "many words and oneextremelylongwordthatcannotfitonasinglelinebecauseitistoolongforit "
            .repeat(4);
    let mut ui = ui(vec![
        Item::label(long.clone()),
        Item::detail(1, long.clone(), long.clone()),
        Item::button(2, long.clone()),
        Item::toggle(3, long.clone(), true),
        Item::text_input(4, "short", long.clone()),
        Item::slider(5, long.clone(), 5),
    ]);
    for (text, x, _, w) in draw(&mut ui).iter().filter(|t| t.1 >= 410 && t.2 < 640) {
        // A wrapped line can end with an invisible space.
        let w = if text.ends_with(' ') { w - 10 } else { *w };
        assert!(x + w <= 1200, "{text:?} ends at {}", x + w);
    }
    ui.show_dialog(Dialog::message(0, long.clone()));
    let joined: String = draw(&mut ui)
        .iter()
        .filter(|t| t.1 > 256)
        .map(|t| t.0.as_str())
        .collect();
    assert!(joined.contains("many words"));
}

#[test]
fn wrapped_labels_push_the_items_below_down() {
    let mut ui = ui(vec![
        Item::label("word ".repeat(100)),
        Item::button(1, "below"),
    ]);
    let (x, y) = find(&mut ui, "below").unwrap();
    let last_line = draw(&mut ui)
        .iter()
        .filter(|t| t.0.starts_with("word"))
        .map(|t| t.2)
        .max();
    assert!(y > last_line.unwrap() + 20);
    assert_eq!(ui.touch(x, y), Some(Event::Click(1)));
}

#[test]
fn the_focused_item_is_visible() {
    let mut ui = ui((0..40)
        .map(|id| Item::button(id, format!("b{id}")))
        .collect());
    press(&mut ui, &[A]);
    for id in (0..40).chain((0..40).rev()) {
        let (_, y) = find(&mut ui, &format!("b{id}")).unwrap_or_else(|| panic!("b{id} is hidden"));
        assert!((88 + 36..=647 - 36).contains(&y), "b{id} is at {y}");
        if id == 39 {
            break;
        }
        ui.input(Down);
    }
}

#[test]
fn changing_items_by_id() {
    let mut ui = ui(vec![
        Item::label_with_id(1, "old"),
        Item::progress(2, "p", 0),
        Item::text_input(3, "t", "x"),
    ]);
    assert!(ui.set_text(1, "new"));
    assert!(find(&mut ui, "new").is_some());
    assert!(ui.set_value(2, 200));
    assert!(matches!(
        ui.item(2),
        Some(Item::Progress { value: 100, .. })
    ));
    assert!(ui.set_text(3, "y"));
    assert_eq!(ui.input_value(3), Some("y"));
    assert!(!ui.set_text(4, "nothing has this id"));
    assert!(!ui.set_value(1, 5));
}

#[test]
fn labels_can_be_translated() {
    let mut ui = ui(vec![Item::toggle(1, "t", true)]);
    ui.labels = Labels {
        back: "Indietro".into(),
        on: "Sì".into(),
        ..Labels::default()
    };
    assert!(find(&mut ui, "Indietro").is_some());
    assert!(find(&mut ui, "Sì").is_some());
    assert!(find(&mut ui, "Exit").is_some());
    ui.exit_on_plus = false;
    assert!(find(&mut ui, "Exit").is_none());
}

struct Counter(i64);

impl Widget for Counter {
    fn draw(&self, c: &mut dyn DrawTarget, a: Rect, th: &Theme, _: bool, _: u32) {
        c.text(&format!("count {}", self.0), a.x, a.y + 35, 20, th.text);
    }
    fn handles_left_right(&self) -> bool {
        true
    }
    fn key(&mut self, key: Key) -> Option<Event> {
        self.0 += if key == Left { -1 } else { 1 };
        Some(Event::Custom(1, self.0))
    }
    fn tap(&mut self, x: i32, y: i32) -> Option<Event> {
        assert!((0..730).contains(&x) && (0..70).contains(&y));
        None
    }
}

#[test]
fn custom_widgets() {
    let mut ui = ui(vec![Item::custom(Counter(5))]);
    let (x, y) = find(&mut ui, "count 5").unwrap();
    assert_eq!(press(&mut ui, &[A, A]), Some(Event::Custom(1, 6)));
    assert_eq!(press(&mut ui, &[Left, Left]), Some(Event::Custom(1, 4)));
    assert_eq!(ui.touch(x, y), None);
    assert!(find(&mut ui, "count 4").is_some());
}
