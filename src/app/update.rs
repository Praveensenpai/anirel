//! Pure state transitions: actions in, state changes and effects out.

use crate::app::actions::Action;
use crate::app::state::{AppState, Focus, MessageKind, SortOrder, View};

/// A side effect the host must perform (I/O stays out of the state layer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Open(String),
    Copy(String),
    Export,
    Rescan,
    /// Re-download the user's list, bypassing the library cache.
    RefreshLibrary,
    /// Fetch the relations of one title, `hops` levels deep.
    Load {
        mal_id: i64,
        hops: usize,
    },
    /// Fetch the relations of the whole library.
    ScanAll,
}

fn apply_nav(state: &mut AppState, action: Action) {
    let flip = |f| match f {
        Focus::List => Focus::Detail,
        Focus::Detail => Focus::List,
    };
    match action {
        Action::Up => move_selection(state, -1),
        Action::Down => move_selection(state, 1),
        Action::PageUp => move_selection(state, -10),
        Action::PageDown => move_selection(state, 10),
        Action::FocusNext | Action::FocusPrev => state.focus = flip(state.focus),
        Action::FocusList => state.focus = Focus::List,
        Action::FocusDetail => state.focus = Focus::Detail,
        Action::ShowFranchises => state.set_view(View::Library),
        Action::ShowGaps => state.set_view(View::Missing),
        Action::NextView => state.set_view(crate::app::actions::next_view(state.view)),
        Action::PrevView => state.set_view(crate::app::actions::prev_view(state.view)),
        Action::ToggleSort => state.set_sort(SortOrder::next(state.sort)),
        _ => {}
    }
}

fn apply_search(state: &mut AppState, action: Action) {
    match action {
        Action::StartSearch => {
            state.search_mode = true;
            state.focus = Focus::List;
        }
        Action::EndSearch => state.search_mode = false,
        Action::Insert(ch) => state.set_filter(format!("{}{ch}", state.filter)),
        Action::Backspace => {
            let mut filter = state.filter.clone();
            filter.pop();
            state.set_filter(filter);
        }
        Action::ClearFilter if state.search_mode => state.search_mode = false,
        Action::ClearFilter => state.set_filter(String::new()),
        _ => {}
    }
}

/// Apply an action to the state.
pub fn apply(state: &mut AppState, action: Action) -> Option<Effect> {
    match action {
        Action::Quit => state.should_quit = true,
        Action::Help => state.show_help = !state.show_help,
        Action::StartSearch
        | Action::EndSearch
        | Action::Insert(_)
        | Action::Backspace
        | Action::ClearFilter => apply_search(state, action),
        Action::Open => return state.focus_target().map(|a| Effect::Open(a.url())),
        Action::Copy => return state.focus_target().map(|a| Effect::Copy(a.url())),
        Action::Export => return Some(Effect::Export),
        Action::Refresh => return Some(Effect::Rescan),
        Action::RefreshLibrary => return Some(Effect::RefreshLibrary),
        Action::ScanAll => return Some(Effect::ScanAll),
        Action::Load => {
            let hops = match state.focus {
                Focus::Detail => 1,
                Focus::List => 3,
            };
            return state.focus_target().map(|a| Effect::Load {
                mal_id: a.mal_id,
                hops,
            });
        }
        other => apply_nav(state, other),
    }
    None
}

fn move_selection(state: &mut AppState, delta: i64) {
    match state.focus {
        Focus::List => {
            let len = state.rows().len();
            if len == 0 {
                return;
            }
            let next = (state.selected as i64 + delta).clamp(0, len as i64 - 1);
            state.selected = next as usize;
            state.member_selected = 0;
            state.detail_root = None;
            state.focus_cluster = None;
        }
        Focus::Detail => {
            // The cursor moves inside the franchise the detail pane shows.
            let Some(cluster) = state.detail_cluster() else {
                return;
            };
            let len = cluster.members.len();
            if len == 0 {
                return;
            }
            let next = (state.member_selected as i64 + delta).clamp(0, len as i64 - 1);
            state.member_selected = next as usize;
        }
    }
}

/// Set a transient message in the status bar.
pub fn notify(state: &mut AppState, text: impl Into<String>, kind: MessageKind) {
    state.message = Some(crate::app::state::StatusMessage {
        text: text.into(),
        kind,
    });
}
