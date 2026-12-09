//! sokkel-egui's dock layout, the counterpart of sokkel-ui's `DockLayout`: an editor's workspace of
//! panes on the left, the right and the bottom around the documents, each a pane's tab strip of
//! panels. The docking (tabs dragged between panes, the panes' edges dragged to resize them) is
//! egui_dock's, one engine for the job, drawn under the tokens; the layout is plain data the app
//! holds, and its steps ([`dock_layout_reduce`]) are the web's.

mod dock_layout;
mod layout;

pub use dock_layout::{
    DockBottomSpan, DockLayout, DockLayoutResponse, DockLayoutWords, DockPanel, DockViewer, dock_layout_storage_id,
};
pub use layout::{
    DOCK_SIDES, DockAction, DockLayoutInput, DockLayoutValue, DockPane, DockPaneInput, DockSide, dock_layout,
    dock_layout_reduce, dock_pane_min, dock_pane_size,
};
