//! Draw overlay on Windows: shapes, ink and the answer card on a layered
//! window above the screen (docs/draw.md). Never posts input.
//!
//! TODO(windows): full GDI+ rendering on a layered window. This module
//! provides the data structures; the actual rendering will be implemented
//! once the overlay window approach is validated on a real Windows desktop.

use freefall_client_core::lines::{DrawCommand, DrawShape};
use std::collections::HashMap;

/// A drawing on the overlay.
#[derive(Debug, Clone)]
pub struct Drawing {
    pub id: String,
    pub shape: DrawShape,
    pub nums: Vec<i64>,
    pub text: Option<String>,
    pub color: Option<String>,
    pub keep: bool,
    pub width: Option<u32>,
}

/// The draw overlay. Manages drawings; rendering is a TODO.
pub struct DrawOverlay {
    drawings: HashMap<String, Drawing>,
    next_id: u32,
}

impl DrawOverlay {
    /// Create a new draw overlay.
    pub fn new() -> Self {
        Self {
            drawings: HashMap::new(),
            next_id: 1,
        }
    }

    /// Add or replace a drawing.
    pub fn add(&mut self, draw: &DrawCommand) -> Result<String, String> {
        let id = draw.id.clone().unwrap_or_else(|| {
            let id = format!("d{}", self.next_id);
            self.next_id += 1;
            id
        });
        let drawing = Drawing {
            id: id.clone(),
            shape: draw.shape,
            nums: draw.nums.clone(),
            text: draw.text.clone(),
            color: draw.color.clone(),
            keep: draw.keep,
            width: draw.width,
        };
        self.drawings.insert(id.clone(), drawing);
        Ok(id)
    }

    /// Erase a drawing by id.
    pub fn erase(&mut self, id: &str) -> bool {
        self.drawings.remove(id).is_some()
    }

    /// Clear all drawings.
    pub fn clear(&mut self) {
        self.drawings.clear();
    }

    /// Get all drawings.
    pub fn drawings(&self) -> &HashMap<String, Drawing> {
        &self.drawings
    }
}

impl Default for DrawOverlay {
    fn default() -> Self {
        Self::new()
    }
}
