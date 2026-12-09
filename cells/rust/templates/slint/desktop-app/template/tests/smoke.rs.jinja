//! Headless smoke test for the hello surface.
//!
//! Mechanism, stated exactly: Slint's testing backend
//! (`i-slint-backend-testing`) simulates a windowing system — no
//! real window is created, no display server is contacted, and no
//! pixels are rendered. The test asserts the bound `greeting`
//! property and drives one real interaction: the Increment button is
//! located by its accessible label and activated through the testing
//! backend's accessible default action, which is the same activation
//! path a click takes. The counter property must move 0 -> 1.

use {{ project_name | replace('-', '_') }}::create_app;

#[test]
fn hello_property_and_one_interaction() {
    i_slint_backend_testing::init_no_event_loop();

    let ui = create_app().expect("window constructs under the testing backend");
    assert_eq!(ui.get_greeting(), "Hello from Slint");
    assert_eq!(ui.get_counter(), 0);

    let buttons = i_slint_backend_testing::ElementHandle::find_by_accessible_label(
        &ui,
        "Increment",
    );
    assert_eq!(buttons.len(), 1, "exactly one Increment button");
    buttons[0].invoke_accessible_default_action();

    assert_eq!(ui.get_counter(), 1, "one activation advances the counter once");
}
