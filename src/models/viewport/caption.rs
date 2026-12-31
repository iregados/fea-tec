/// Element result and index to show under the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ElementReadout {
    Diagram(usize),
    Deformed(usize),
}

/// Viewport heading and optional element readout.
#[derive(Debug)]
pub(crate) struct ViewportCaption {
    pub(crate) header: String,
    pub(crate) readout: Option<ElementReadout>,
}
