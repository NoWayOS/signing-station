// SPDX-License-Identifier: MIT OR Apache-2.0
//! The station's application: its screens and what happens between them.
//!
//! The screens are written in TSX (`tsx/`) and converted to Rust by Screen
//! Compiler (`src/generated/`, never edited by hand). This file is the
//! logic: which screen is showing. It is the same code on the device (the
//! UI protection domain, `pds/ui`), in the browser window while you work
//! (`make dev`) and in the tests (`tests/app.rs`).
//!
//! Today there is one screen, `station`: the station's name, and that it
//! has no network. It has nothing to press, so no input changes it.
//!
//! No heap, no panics, no `unsafe`: the workspace's lints hold every line
//! to that, as NoWayOS's own code is held.

#![no_std]

pub mod generated;

use generated::{CAPACITY, SCREENS, TEXT};
use nowayos_display::Rect;
use nowayos_input::InputEvent;
use nowayos_ui::{TextMetrics, Tree, UiError};

/// The screen the application starts on: its TSX file's name.
pub const FIRST: &str = "station";

/// The application: its tree, laid out for the display, and where it is.
pub struct App {
    tree: Tree<CAPACITY, TEXT>,
    /// The screen showing: its TSX file's name.
    showing: &'static str,
    metrics: TextMetrics,
    viewport: Rect,
}

impl App {
    /// The application on its first screen, laid out in `viewport` with
    /// `metrics`: the theme's font at the display's device scale.
    ///
    /// # Errors
    ///
    /// A [`UiError`] if the screen cannot be built or laid out.
    pub fn new(metrics: TextMetrics, viewport: Rect) -> Result<Self, UiError> {
        let mut app = Self {
            tree: Tree::new(),
            showing: FIRST,
            metrics,
            viewport,
        };
        app.show(FIRST)?;
        Ok(app)
    }

    /// The tree to draw.
    #[must_use]
    pub const fn tree(&self) -> &Tree<CAPACITY, TEXT> {
        &self.tree
    }

    /// The tree, to draw only what changed and then mark it drawn.
    pub const fn tree_mut(&mut self) -> &mut Tree<CAPACITY, TEXT> {
        &mut self.tree
    }

    /// The screen showing: its TSX file's name.
    #[must_use]
    pub const fn screen(&self) -> &'static str {
        self.showing
    }

    /// One input event. Returns the name of the button it pressed, if it
    /// pressed one - for the log, which never holds anything typed. The
    /// station's one screen has no button, so there is none yet.
    ///
    /// # Errors
    ///
    /// A [`UiError`] if a screen cannot be built.
    pub fn handle(&mut self, event: InputEvent) -> Result<Option<&'static str>, UiError> {
        // The tree still takes the event, so focus and what is drawn stay
        // its own; nothing on this screen acts on it.
        let _ = self.tree.handle(event);
        Ok(None)
    }

    /// Replaces what is showing with the screen `name` - a TSX file's name -
    /// wiping whatever was typed.
    ///
    /// # Errors
    ///
    /// [`UiError::NoRoot`] for a name no screen has, or the tree's error if
    /// the screen does not fit it.
    pub fn show(&mut self, name: &str) -> Result<(), UiError> {
        let Some(&(screen, build)) = SCREENS.iter().find(|(screen, _)| *screen == name) else {
            return Err(UiError::NoRoot);
        };
        self.tree.clear();
        let root = build(&mut self.tree)?;
        self.tree.set_root(root)?;
        self.tree.layout(self.viewport, &self.metrics)?;
        self.showing = screen;
        Ok(())
    }
}
