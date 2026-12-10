//! Snippet: list data through a model.
//!
//! Lists render from a model the core owns (`VecModel` here; swap in
//! any `slint::Model` implementation for database- or file-backed
//! data). The surface never copies the list into markup state.
//! Compile-checked against slint = "=1.19.1" as an example target.

use std::rc::Rc;

use slint::{Model, VecModel};

slint::slint! {
    import { ListView } from "std-widgets.slint";
    export component Demo inherits Window {
        in property <[string]> names;
        ListView {
            for name in root.names: Text { text: name; }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Demo::new()?;

    let names = Rc::new(VecModel::from(vec![
        slint::SharedString::from("alpha"),
        slint::SharedString::from("beta"),
    ]));
    // Mutating the model updates the surface; no re-binding needed.
    names.push(slint::SharedString::from("gamma"));
    assert_eq!(names.row_count(), 3);

    ui.set_names(slint::ModelRc::from(names));
    Ok(())
}
