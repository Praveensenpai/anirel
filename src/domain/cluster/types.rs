//! Graph and franchise cluster data structures.

use std::collections::HashMap;

use crate::domain::model::{Anime, LibraryEntry};
use crate::domain::relation::RelationKind;

/// A directed edge in the relation graph.
#[derive(Debug, Clone, Copy)]
pub struct Edge {
    pub to: i64,
    pub kind: RelationKind,
}

/// The relation graph for everything we know about.
#[derive(Debug, Default)]
pub struct RelationGraph {
    pub(super) media: HashMap<i64, Anime>,
    pub(super) edges: HashMap<i64, Vec<Edge>>,
}

impl RelationGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_media(&mut self, anime: Anime) {
        self.media.insert(anime.mal_id, anime);
    }

    pub fn add_edge(&mut self, from: i64, to: i64, kind: RelationKind) {
        if from == to {
            return;
        }
        let list = self.edges.entry(from).or_default();
        if !list.iter().any(|e| e.to == to && e.kind == kind) {
            list.push(Edge { to, kind });
        }
    }

    pub fn media(&self, mal_id: i64) -> Option<&Anime> {
        self.media.get(&mal_id)
    }

    /// Every edge in the graph.
    pub fn edges(&self) -> impl Iterator<Item = (i64, &[Edge])> {
        self.edges
            .iter()
            .map(|(from, edges)| (*from, edges.as_slice()))
    }

    pub fn edges_of(&self, mal_id: i64) -> &[Edge] {
        self.edges.get(&mal_id).map_or(&[], Vec::as_slice)
    }

    pub fn contains(&self, mal_id: i64) -> bool {
        self.media.contains_key(&mal_id)
    }

    pub fn media_count(&self) -> usize {
        self.media.len()
    }

    /// Every title known to the graph.
    pub fn all_media(&self) -> Vec<Anime> {
        self.media.values().cloned().collect()
    }

    /// All ids that should be expanded further (relations of relations).
    pub fn neighbours(&self, mal_id: i64) -> Vec<i64> {
        self.edges_of(mal_id).iter().map(|e| e.to).collect()
    }
}

/// One title inside a franchise.
#[derive(Debug, Clone)]
pub struct ClusterMember {
    pub anime: Anime,
    /// Relation kind to the previous title in watch order.
    pub relation: RelationKind,
    pub entry: Option<LibraryEntry>,
}

impl ClusterMember {
    /// Not on the user's list at all.
    pub fn is_missing(&self) -> bool {
        self.entry.is_none()
    }

    /// On the list but not finished yet.
    pub fn is_unwatched(&self) -> bool {
        self.entry
            .as_ref()
            .is_some_and(|e| !e.status.is_completed())
    }

    /// Needs attention: either absent from the list or still unwatched.
    pub fn needs_action(&self) -> bool {
        self.is_missing() || self.is_unwatched()
    }

    pub fn total_duration_minutes(&self) -> Option<i64> {
        self.anime.total_duration_minutes()
    }

    pub fn watched_duration_minutes(&self) -> i64 {
        let ep_dur = self.anime.episode_duration_minutes();
        if let Some(entry) = &self.entry {
            if entry.status.is_completed() {
                self.anime
                    .episodes
                    .unwrap_or(entry.episodes_watched)
                    .max(entry.episodes_watched)
                    * ep_dur
            } else {
                entry.episodes_watched * ep_dur
            }
        } else {
            0
        }
    }

    pub fn left_duration_minutes(&self) -> i64 {
        let total = self.total_duration_minutes().unwrap_or(0);
        let watched = self.watched_duration_minutes();
        total.saturating_sub(watched)
    }
}

/// A franchise: the root title plus every related title we found.
#[derive(Debug, Clone)]
pub struct Cluster {
    pub root_id: i64,
    pub name: String,
    pub members: Vec<ClusterMember>,
    /// The highest score the user gave to any title in this franchise.
    pub best_score: Option<i64>,
}

impl Cluster {
    pub fn owned_count(&self) -> usize {
        self.members.iter().filter(|m| !m.is_missing()).count()
    }

    pub fn missing_count(&self) -> usize {
        self.members.iter().filter(|m| m.is_missing()).count()
    }

    /// Titles that are missing *or* still unwatched.
    pub fn action_count(&self) -> usize {
        self.members.iter().filter(|m| m.needs_action()).count()
    }

    pub fn total_count(&self) -> usize {
        self.members.len()
    }

    pub fn missing(&self) -> impl Iterator<Item = &ClusterMember> {
        self.members.iter().filter(|m| m.is_missing())
    }

    pub fn member_ids(&self) -> Vec<i64> {
        self.members.iter().map(|m| m.anime.mal_id).collect()
    }

    pub fn total_duration_minutes(&self) -> i64 {
        self.members
            .iter()
            .filter_map(|m| m.total_duration_minutes())
            .sum()
    }

    pub fn watched_duration_minutes(&self) -> i64 {
        self.members
            .iter()
            .map(|m| m.watched_duration_minutes())
            .sum()
    }

    pub fn left_duration_minutes(&self) -> i64 {
        self.members.iter().map(|m| m.left_duration_minutes()).sum()
    }
}
