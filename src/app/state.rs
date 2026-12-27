//! Application state and pure state transitions.

mod types;
pub use types::{
    CoverPlacement, Focus, InitialLoading, Loading, MessageKind, Row, ScanStatus, SortOrder,
    StatusMessage, View,
};

use std::collections::{HashMap, HashSet};

use crate::app::fuzzy;
use crate::config::Scope;
use crate::domain::cluster::{Cluster, RelationGraph, build_clusters};
use crate::domain::model::{Anime, Library, LibraryEntry};
use crate::domain::relation::RelationKind;

/// The complete application state.
pub struct AppState {
    pub user: String,
    pub library: Library,
    pub graph: RelationGraph,
    /// Franchises that have been loaded so far.
    pub clusters: Vec<Cluster>,
    pub view: View,
    pub sort: SortOrder,
    pub filter: String,
    pub search_mode: bool,
    pub selected: usize,
    pub member_selected: usize,
    pub focus: Focus,
    pub show_help: bool,
    pub should_quit: bool,
    pub message: Option<StatusMessage>,
    pub loading: Option<Loading>,
    pub initial_loading: Option<InitialLoading>,
    pub scan: ScanStatus,
    pub scope: Scope,
    /// Which franchise the detail pane shows. `None` follows the selection.
    pub detail_root: Option<i64>,
    /// A franchise rooted at a specific title, shown after a dive.
    pub focus_cluster: Option<crate::domain::cluster::Cluster>,
    pub covers: HashMap<i64, Option<crate::art::CoverArt>>,
    pub fetching_covers: HashSet<i64>,
    pub active_cover: std::cell::Cell<Option<CoverPlacement>>,
    pub graphics: crate::art::GraphicsSupport,
    rows: Vec<Row>,
}

/// Does a title match the filter? Original romaji, English or Japanese title.
fn matches_filter(anime: &Anime, filter: &str) -> bool {
    fuzzy::matches(&anime.title, filter)
        || anime
            .title_english
            .as_deref()
            .is_some_and(|title| fuzzy::matches(title, filter))
        || anime
            .title_japanese
            .as_deref()
            .is_some_and(|title| fuzzy::matches(title, filter))
}

impl AppState {
    pub fn new(user: String, library: Library, scope: Scope) -> Self {
        let mut state = Self {
            user,
            library,
            graph: RelationGraph::new(),
            clusters: Vec::new(),
            view: View::Library,
            sort: SortOrder::Alphabetical,
            filter: String::new(),
            search_mode: false,
            selected: 0,
            member_selected: 0,
            focus: Focus::List,
            show_help: false,
            should_quit: false,
            message: None,
            loading: None,
            initial_loading: None,
            scan: ScanStatus::default(),
            scope,
            detail_root: None,
            focus_cluster: None,
            covers: HashMap::new(),
            fetching_covers: HashSet::new(),
            active_cover: std::cell::Cell::new(None),
            graphics: crate::art::detect_graphics(),
            rows: Vec::new(),
        };
        state.rebuild_rows();
        state
    }

    pub fn set_initial_loading(&mut self, user: String) {
        self.initial_loading = Some(InitialLoading {
            user,
            count: 0,
            error: None,
        });
    }

    pub fn update_initial_progress(&mut self, count: usize) {
        if let Some(loading) = &mut self.initial_loading {
            loading.count = count;
        }
    }

    pub fn complete_initial_loading(&mut self, library: Library) {
        self.initial_loading = None;
        self.library = library;
        self.rebuild();
    }

    pub fn fail_initial_loading(&mut self, error: String) {
        if let Some(loading) = &mut self.initial_loading {
            loading.error = Some(error);
        }
    }

    /// Integrate newly resolved titles and recompute the franchises.
    pub fn ingest(&mut self, anime: Anime, relations: Vec<(i64, RelationKind)>) {
        let from = anime.mal_id;
        if let Some(entry) = self.library.get_mut(from) {
            entry.anime = anime.clone();
        }
        self.graph.insert_media(anime);
        for (target, kind) in relations {
            self.graph.add_edge(from, target, kind);
        }
    }

    /// Recompute franchises and the visible rows.
    pub fn rebuild(&mut self) {
        self.clusters = build_clusters(&self.graph, &self.library);
        self.rebuild_rows();
    }

    fn library_rows(&self, filter: &str) -> Vec<Row> {
        let mut entries: Vec<(usize, &LibraryEntry)> =
            self.library.entries.iter().enumerate().collect();
        match self.sort {
            SortOrder::Alphabetical => {
                entries.sort_by_key(|(_, e)| e.anime.display_title().to_lowercase());
            }
            SortOrder::LastUpdated => {
                entries.sort_by_key(|(_, a)| std::cmp::Reverse(a.updated_at.unwrap_or(0)));
            }
            SortOrder::Score => entries.sort_by_key(|(_, a)| std::cmp::Reverse(a.score)),
            SortOrder::Year => entries.sort_by_key(|(_, a)| std::cmp::Reverse(a.anime.year)),
        }
        entries
            .into_iter()
            .filter(|(_, e)| filter.is_empty() || matches_filter(&e.anime, filter))
            .map(|(idx, _)| Row::Library(idx))
            .collect()
    }

    fn missing_rows(&self, filter: &str) -> Vec<Row> {
        let mut rows = Vec::new();
        for (ci, cluster) in self.clusters.iter().enumerate() {
            let name_match = filter.is_empty() || cluster.name.to_lowercase().contains(filter);
            for (mi, member) in cluster.members.iter().enumerate() {
                if !member.needs_action() || !member.relation.is_gap_relevant() {
                    continue;
                }
                if name_match || matches_filter(&member.anime, filter) {
                    rows.push(Row::Gap {
                        cluster: ci,
                        member: mi,
                    });
                }
            }
        }
        rows
    }

    fn rebuild_rows(&mut self) {
        let filter = self.filter.to_lowercase();
        self.rows = match self.view {
            View::Library => self.library_rows(&filter),
            View::Missing => self.missing_rows(&filter),
        };
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }
        self.member_selected = 0;
    }

    pub fn set_sort(&mut self, sort: SortOrder) {
        self.sort = sort;
        self.selected = 0;
        self.member_selected = 0;
        self.rebuild_rows();
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn set_view(&mut self, view: View) {
        self.view = view;
        self.selected = 0;
        self.member_selected = 0;
        self.rebuild_rows();
    }

    pub fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        self.selected = 0;
        self.member_selected = 0;
        self.rebuild_rows();
    }

    /// The library entry the current row points at.
    pub fn current_entry(&self) -> Option<&LibraryEntry> {
        match self.rows.get(self.selected) {
            Some(Row::Library(index)) => self.library.entries.get(*index),
            Some(Row::Gap { cluster, member }) => self
                .clusters
                .get(*cluster)
                .and_then(|c| c.members.get(*member))
                .and_then(|m| self.library.get(m.anime.mal_id)),
            None => None,
        }
    }

    /// The franchise the detail pane shows.
    ///
    /// When a related title has been loaded from inside a franchise, the
    /// pane follows it - that is how you dive from Yuru Camp into
    /// Heya Camp's own subtree.
    pub fn detail_cluster(&self) -> Option<&Cluster> {
        if let Some(cluster) = &self.focus_cluster {
            return Some(cluster);
        }
        if let Some(root) = self.detail_root
            && let Some(cluster) = self.clusters.iter().find(|c| c.root_id == root)
        {
            return Some(cluster);
        }
        self.selection_cluster()
    }

    /// The member highlighted in the detail pane.
    pub fn detail_member(&self) -> Option<&crate::domain::cluster::ClusterMember> {
        self.detail_cluster()?.members.get(self.member_selected)
    }

    /// Point the detail pane at a specific franchise.
    pub fn show_cluster(&mut self, root_id: i64) {
        self.detail_root = Some(root_id);
        self.focus_cluster = None;
        self.member_selected = 0;
    }

    /// Point the detail pane at a franchise rooted at one title.
    pub fn show_focus_cluster(&mut self, cluster: crate::domain::cluster::Cluster) {
        self.focus_cluster = Some(cluster);
        self.detail_root = None;
        self.member_selected = 0;
    }

    /// The franchise the current row belongs to, if it has been loaded.
    pub fn selection_cluster(&self) -> Option<&Cluster> {
        match self.rows.get(self.selected) {
            Some(Row::Library(index)) => {
                let mal_id = self.library.entries.get(*index)?.anime.mal_id;
                self.cluster_for(mal_id)
            }
            Some(Row::Gap { cluster, .. }) => self.clusters.get(*cluster),
            None => None,
        }
    }

    /// The loaded franchise that contains this title.
    pub fn cluster_for(&self, mal_id: i64) -> Option<&Cluster> {
        self.clusters
            .iter()
            .find(|cluster| cluster.members.iter().any(|m| m.anime.mal_id == mal_id))
    }

    /// The title the keyboard acts on.
    ///
    /// In the franchise pane that is the highlighted member - so `L` loads
    /// *that* title's franchise and `o` opens *that* title's page. In the
    /// library pane it is simply the selected entry.
    pub fn focus_target(&self) -> Option<&Anime> {
        match self.focus {
            Focus::Detail => self.detail_member().map(|member| &member.anime),
            Focus::List => self.current_anime(),
        }
    }

    /// The anime the user should act on (open/copy/load).
    pub fn current_anime(&self) -> Option<&Anime> {
        let mal_id = match self.rows.get(self.selected) {
            Some(Row::Library(index)) => self.library.entries.get(*index)?.anime.mal_id,
            Some(Row::Gap { cluster, member }) => {
                self.clusters
                    .get(*cluster)?
                    .members
                    .get(*member)?
                    .anime
                    .mal_id
            }
            None => return None,
        };
        if let Some(anime) = self.graph.media(mal_id) {
            return Some(anime);
        }
        match self.rows.get(self.selected) {
            Some(Row::Library(index)) => Some(&self.library.entries.get(*index)?.anime),
            Some(Row::Gap { cluster, member }) => {
                Some(&self.clusters.get(*cluster)?.members.get(*member)?.anime)
            }
            None => None,
        }
    }

    /// Total number of missing or unwatched entries in the loaded franchises.
    pub fn total_gaps(&self) -> usize {
        self.clusters
            .iter()
            .flat_map(|c| c.members.iter())
            .filter(|m| m.needs_action() && m.relation.is_gap_relevant())
            .count()
    }

    pub fn library_entry(&self, mal_id: i64) -> Option<&LibraryEntry> {
        self.library.get(mal_id)
    }

    pub fn cover_for(&self, mal_id: i64) -> Option<&crate::art::CoverArt> {
        self.covers.get(&mal_id).and_then(|c| c.as_ref())
    }

    pub fn is_fetching_cover(&self, mal_id: i64) -> bool {
        self.fetching_covers.contains(&mal_id)
    }

    pub fn set_cover(&mut self, mal_id: i64, cover: Option<crate::art::CoverArt>) {
        self.fetching_covers.remove(&mal_id);
        self.covers.insert(mal_id, cover);
    }
}
