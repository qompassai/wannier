//! Snippet: factored operations over the core store
//! (docs/SNIPPETS.md #2). The shape both surfaces share: plain
//! methods on the surface's app type, each delegating to the
//! framework-free core, errors kept as state for the status
//! line. Presentation (listeners, keys) calls these and only
//! these.

use gpui_dual_app_core::{ItemStore, StoreError};

/// The surface-side app state: the core store plus the two
/// pieces of presentation state (the draft being edited, the
/// last refusal to show).
pub struct StoreOps {
    store: ItemStore,
    draft: String,
    last_error: Option<StoreError>,
    next_id: u64,
}

impl StoreOps {
    /// A store seeded the way the template seeds both surfaces.
    pub fn seeded() -> Self {
        let mut store = ItemStore::new();
        let first = store.insert(1, "alpha");
        assert!(first.is_ok(), "seed insert is valid by construction");
        let second = store.insert(2, "beta");
        assert!(second.is_ok(), "seed insert is valid by construction");
        Self {
            store,
            draft: String::new(),
            last_error: None,
            next_id: 3,
        }
    }

    /// Read access to the core store (list/get/len for views
    /// and tests).
    pub fn store(&self) -> &ItemStore {
        &self.store
    }

    /// The stored names, in insertion order.
    pub fn store_names(&self) -> Vec<String> {
        self.store
            .list()
            .iter()
            .map(|item| item.name().to_string())
            .collect()
    }

    /// Replace the draft text (the input surfaces' edit op).
    pub fn set_draft(&mut self, text: &str) {
        self.draft = text.to_string();
    }

    /// Insert the current draft as a new item.
    pub fn add_draft(&mut self) -> Result<(), StoreError> {
        let name = self.draft.clone();
        let id = self.next_id;
        match self.store.insert(id, &name) {
            Ok(()) => {
                self.next_id += 1;
                self.draft.clear();
                self.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.last_error = Some(error);
                Err(error)
            }
        }
    }

    /// Remove one item by id.
    pub fn remove_by_id(&mut self, id: u64) -> Result<(), StoreError> {
        match self.store.remove(id) {
            Ok(()) => {
                self.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.last_error = Some(error);
                Err(error)
            }
        }
    }

    /// The one status line both surfaces present identically.
    pub fn status_text(&self) -> String {
        match &self.last_error {
            Some(error) => format!("error: {error}"),
            None => format!(
                "{} item(s) — draft: {}",
                self.store.len_items(),
                self.draft
            ),
        }
    }
}
