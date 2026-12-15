use crate::{
    formatter::OptionFormatter,
    list_option::ListOption,
    terminal::test::match_text,
    test::fake_backend,
    ui::{Key, KeyModifiers},
    InquireError, Select,
};

#[test]
/// Tests that a closure that actually closes on a variable can be used
/// as a Select formatter.
fn closure_formatter() {
    let mut backend = fake_backend(vec![Key::Down(KeyModifiers::NONE), Key::Enter]);

    let formatter: OptionFormatter<'_, i32> = &|_| String::from("Thanks!");
    let options = vec![1, 2, 3];

    let ans = Select::new("Question", options)
        .with_formatter(formatter)
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(1, 2), ans);
}

#[test]
// Anti-regression test: https://github.com/mikaelmello/inquire/issues/29
fn enter_arrow_on_empty_list_does_not_panic() {
    let mut backend = fake_backend(vec![
        Key::Char('9', KeyModifiers::NONE),
        Key::Enter,
        Key::Backspace,
        Key::Char('3', KeyModifiers::NONE),
        Key::Enter,
    ]);

    let options = vec![1, 2, 3];

    let ans = Select::new("Question", options)
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(2, 3), ans);
}

#[test]
// Anti-regression test: https://github.com/mikaelmello/inquire/issues/30
fn down_arrow_on_empty_list_does_not_panic() {
    let mut backend = fake_backend(vec![
        Key::Char('9', KeyModifiers::NONE),
        Key::Down(KeyModifiers::NONE),
        Key::Backspace,
        Key::Char('3', KeyModifiers::NONE),
        Key::Down(KeyModifiers::NONE),
        Key::Backspace,
        Key::Enter,
    ]);

    let options = vec![1, 2, 3];

    let ans = Select::new("Question", options)
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(0, 1), ans);
}

#[test]
// Anti-regression test: https://github.com/mikaelmello/inquire/issues/195
fn starting_cursor_is_respected() {
    let mut backend = fake_backend(vec![Key::Enter]);

    let options = vec![1, 2, 3];

    let ans = Select::new("Question", options)
        .with_starting_cursor(2)
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(2, 3), ans);
}

#[test]
fn naive_assert_fuzzy_match_as_default_scorer() {
    let mut backend = fake_backend(vec![
        Key::Char('w', KeyModifiers::NONE),
        Key::Char('r', KeyModifiers::NONE),
        Key::Char('r', KeyModifiers::NONE),
        Key::Char('y', KeyModifiers::NONE),
        Key::Enter,
    ]);

    let options = vec![
        "Banana",
        "Apple",
        "Strawberry",
        "Grapes",
        "Lemon",
        "Tangerine",
        "Watermelon",
        "Orange",
        "Pear",
        "Avocado",
        "Pineapple",
    ];

    let ans = Select::new("Question", options)
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(2, "Strawberry"), ans);
}

#[test]
fn chars_do_not_affect_prompt_without_filtering() {
    let mut backend = fake_backend(vec![
        Key::Char('w', KeyModifiers::NONE),
        Key::Char('r', KeyModifiers::NONE),
        Key::Char('r', KeyModifiers::NONE),
        Key::Char('y', KeyModifiers::NONE),
        Key::Enter,
    ]);

    let options = vec![
        "Banana",
        "Apple",
        "Strawberry",
        "Grapes",
        "Lemon",
        "Tangerine",
        "Watermelon",
        "Orange",
        "Pear",
        "Avocado",
        "Pineapple",
    ];

    let ans = Select::new("Question", options)
        .without_filtering()
        .prompt_with_backend(&mut backend, false)
        .unwrap();

    assert_eq!(ListOption::new(0, "Banana"), ans);
}

#[test]
// Anti-regression test: https://github.com/mikaelmello/inquire/issues/294
fn first_option_renders_on_new_line_without_filtering() {
    use crate::{
        terminal::test::MockTerminal,
        ui::{Backend, InputReader, Key, RenderConfig},
    };
    use std::collections::VecDeque;

    // Create input reader
    struct MockInputReader;
    impl InputReader for MockInputReader {
        fn read_key(&mut self) -> crate::error::InquireResult<Key> {
            Ok(Key::Enter)
        }
    }

    let mut output = VecDeque::new();
    let terminal = MockTerminal::new(&mut output);
    let input_reader = MockInputReader;
    let render_config = RenderConfig::default();

    let options = vec!["Option 1", "Option 2", "Option 3"];

    {
        let mut backend = Backend::new(input_reader, terminal, render_config).unwrap();
        let _ans = Select::new("Select rating", options)
            .without_filtering()
            .prompt_with_backend(&mut backend, false)
            .unwrap();
    }

    // The key assertion is that there should be a newline after the prompt
    // Before the bug fix, the first option would appear on the same line as the prompt
    // After the bug fix, there should be a newline separating them

    // We're testing that with without_filtering(), the newline appears after the prompt
    match_text(&mut output, "?");
    match_text(&mut output, " ");
    match_text(&mut output, "Select rating");
    match_text(&mut output, " ");
    match_text(&mut output, "\r");
    match_text(&mut output, "\n");
}

#[test]
fn ansi_escape_codes_do_not_match_filter() {
    let option = "\x1b[32mApple\x1b[0m";

    assert_eq!(
        None,
        Select::<&str>::DEFAULT_SCORER("32m", &option, option, 0)
    );
}

#[test]
fn ansi_escape_codes_do_not_affect_matching_visible_text() {
    let colored = "\x1b[32mApple\x1b[0m";
    let plain = "Apple";
    let score = |input, option| Select::<&str>::DEFAULT_SCORER(input, &option, option, 0);

    assert!(score("app", colored).is_some());
    assert_eq!(score("app", plain), score("app", colored));
    assert_eq!(score("Apple", plain), score("Apple", colored));
}

#[test]
fn auto_select_submits_the_only_match_without_enter() {
    let mut backend = fake_backend(Key::char_keys_from_str("car"));
    let ans = Select::new("Question", vec!["cat", "dog", "car"])
        .prompt_with_backend(&mut backend, true)
        .unwrap();

    assert_eq!(ListOption::new(2, "car"), ans);
}

#[test]
fn auto_select_uses_the_custom_scorer_and_adjusted_cursor() {
    let mut backend = fake_backend(Key::char_keys_from_str("x"));
    let ans = Select::new("Question", vec!["cat", "dog", "car"])
        .with_starting_cursor(2)
        .with_reset_cursor(false)
        .with_scorer(&|input, _, _, index| (input.is_empty() || index == 1).then_some(0))
        .prompt_with_backend(&mut backend, true)
        .unwrap();

    assert_eq!(ListOption::new(1, "dog"), ans);
}

#[test]
fn single_match_still_requires_enter_by_default() {
    let mut keys = Key::char_keys_from_str("car");
    keys.push(Key::Escape);
    let mut backend = fake_backend(keys);
    let result = Select::new("Question", vec!["cat", "dog", "car"])
        .prompt_with_backend(&mut backend, false);

    assert!(matches!(result, Err(InquireError::OperationCanceled)));
}

fn assert_auto_select_cancels(prompt: Select<'_, &str>, mut keys: Vec<Key>) {
    keys.push(Key::Escape);
    let mut backend = fake_backend(keys);
    let result = prompt.prompt_with_backend(&mut backend, true);
    assert!(matches!(result, Err(InquireError::OperationCanceled)));
}

#[test]
fn auto_select_waits_for_a_single_match_across_all_pages() {
    let prompt = Select::new("Question", vec!["cat", "dog", "car"]);
    assert_auto_select_cancels(prompt.clone(), Key::char_keys_from_str("x"));
    assert_auto_select_cancels(prompt.with_page_size(1), Key::char_keys_from_str("ca"));
}

#[test]
fn auto_select_requires_a_nonempty_filter_edit() {
    let options = vec!["cat", "dog", "car"];
    let prompt = Select::new("Question", options).with_starting_filter_input("car");
    assert_auto_select_cancels(prompt.clone(), vec![]);
    assert_auto_select_cancels(
        prompt,
        vec![Key::Down(KeyModifiers::NONE), Key::Left(KeyModifiers::NONE)],
    );

    let single = Select::new("Question", vec!["cat"]);
    assert_auto_select_cancels(
        single.clone().with_starting_filter_input("c"),
        vec![Key::Backspace],
    );
    assert_auto_select_cancels(single.without_filtering(), Key::char_keys_from_str("c"));
}
