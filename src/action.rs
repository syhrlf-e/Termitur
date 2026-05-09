use std::path::PathBuf;
use uuid::Uuid;

pub type TabId = Uuid;
pub type PaneId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum Action {
    NewTab,
    CloseTab(TabId),
    RenameTab(TabId, String),
    SwitchTab(TabId),
    NextTab,
    PrevTab,
    AddToGroup(TabId, String),

    SplitVertical,
    SplitHorizontal,
    ClosePane(PaneId),
    FocusPane(Direction),
    ResizePane(PaneId, f32),

    SendInput(PaneId, String),
    RestartShell(PaneId),
    RelocateFolder(TabId),

    OpenFolder(PathBuf),
    CopyToClipboard(String),
    Exit,
    NoOp,
}
