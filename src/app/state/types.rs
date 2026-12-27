//! State enums and value types for the application.

use crate::domain::model::Anime;

/// Order in which the library list is sorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    /// Alphabetical by display title (A→Z).
    Alphabetical,
    /// Original MAL list order (most-recently-updated first).
    LastUpdated,
    /// User score descending; unscored entries last.
    Score,
    /// Release year descending; unknown-year entries last.
    Year,
}

impl SortOrder {
    /// Short label shown in the footer.
    pub fn label(self) -> &'static str {
        match self {
            Self::Alphabetical => "A–Z",
            Self::LastUpdated => "Last Updated",
            Self::Score => "Score",
            Self::Year => "Year",
        }
    }

    /// Cycle to the next sort mode.
    pub fn next(self) -> Self {
        match self {
            Self::Alphabetical => Self::LastUpdated,
            Self::LastUpdated => Self::Score,
            Self::Score => Self::Year,
            Self::Year => Self::Alphabetical,
        }
    }
}

/// Which list the main pane is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// Your own MyAnimeList entries.
    Library,
    /// Related entries missing from the loaded franchises.
    Missing,
}

impl View {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Library => "Library",
            Self::Missing => "Missing",
        }
    }
}

/// Which pane has keyboard focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    List,
    Detail,
}

/// A row in the main list.
#[derive(Debug, Clone, Copy)]
pub enum Row {
    /// An entry of the user's library, by index.
    Library(usize),
    /// A missing entry of a loaded franchise.
    Gap { cluster: usize, member: usize },
}

/// A load that is currently in flight.
#[derive(Debug, Clone)]
pub struct Loading {
    pub anime: Anime,
    pub detail: String,
    /// How many relation hops to follow.
    pub hops: usize,
}

/// Initial library load state when starting with cold cache.
#[derive(Debug, Clone)]
pub struct InitialLoading {
    pub user: String,
    pub count: usize,
    pub error: Option<String>,
}

/// Scan progress shown in the status bar.
#[derive(Debug, Clone, Default)]
pub struct ScanStatus {
    pub done: usize,
    pub total: usize,
    pub running: bool,
    pub error: Option<String>,
}

/// Transient message shown under the status bar.
#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub text: String,
    pub kind: MessageKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Success,
    Error,
}

/// Placement coordinates for a native terminal graphic cover image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverPlacement {
    pub mal_id: i64,
    pub x: u16,
    pub y: u16,
    pub cols: u16,
    pub rows: u16,
}
