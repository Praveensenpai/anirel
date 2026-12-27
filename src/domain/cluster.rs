//! Relation graph, franchise clustering and watch-order computation.

mod types;
pub use types::{Cluster, ClusterMember, Edge, RelationGraph};

use std::collections::{HashMap, HashSet};

use super::model::{Anime, Library};
use super::relation::RelationKind;
use super::watch_order::order_members;

/// Disjoint-set over anime ids.
#[derive(Debug)]
struct UnionFind {
    parent: HashMap<i64, i64>,
}

impl UnionFind {
    fn new() -> Self {
        Self {
            parent: HashMap::new(),
        }
    }

    fn find(&mut self, x: i64) -> i64 {
        let p = *self.parent.entry(x).or_insert(x);
        if p == x {
            return x;
        }
        let root = self.find(p);
        self.parent.insert(x, root);
        root
    }

    fn union(&mut self, a: i64, b: i64) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent.insert(rb, ra);
        }
    }
}

/// Build franchises from the relation graph.
///
/// Only clusters that contain at least one title from the user's library are
/// returned - a chain of titles the user does not own is noise.
pub fn build_clusters(graph: &RelationGraph, library: &Library) -> Vec<Cluster> {
    let mut uf = UnionFind::new();
    for anime in graph.media.values() {
        uf.find(anime.mal_id);
    }

    // Franchise edges merge titles into one family.
    for (from, edges) in &graph.edges {
        for edge in edges {
            if !edge.kind.is_franchise() {
                continue;
            }
            if graph.contains(*from) && graph.contains(edge.to) {
                uf.union(*from, edge.to);
            }
        }
    }

    let mut groups: HashMap<i64, Vec<i64>> = HashMap::new();
    for anime in graph.media.values() {
        let root = uf.find(anime.mal_id);
        groups.entry(root).or_default().push(anime.mal_id);
    }

    let mut clusters: Vec<Cluster> = groups
        .into_values()
        .filter(|ids| ids.iter().any(|id| library.contains(*id)))
        .filter_map(|ids| build_cluster(graph, library, &ids))
        .collect();

    // Most to catch up on first; franchises the user rates highly win ties.
    clusters.sort_by(|a, b| {
        b.missing_count()
            .cmp(&a.missing_count())
            .then_with(|| b.best_score.cmp(&a.best_score))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    clusters
}

fn franchise_neighbours(graph: &RelationGraph, id: i64) -> Vec<i64> {
    let mut found: Vec<i64> = graph
        .edges_of(id)
        .iter()
        .filter(|e| e.kind.is_franchise() && e.to != id && graph.contains(e.to))
        .map(|e| e.to)
        .collect();
    for (other, edges) in graph.edges() {
        if other != id
            && graph.contains(other)
            && edges.iter().any(|e| e.to == id && e.kind.is_franchise())
        {
            found.push(other);
        }
    }
    found
}

/// The titles related to one seed, following franchise edges outwards.
pub fn related_to(
    graph: &RelationGraph,
    library: &Library,
    seed: i64,
    hops: usize,
) -> Option<Cluster> {
    if !graph.contains(seed) {
        return None;
    }
    let mut seen: HashSet<i64> = HashSet::from([seed]);
    let mut ids: Vec<i64> = vec![seed];
    let mut frontier: Vec<i64> = vec![seed];
    for _ in 0..hops {
        let next = expand_frontier(graph, &frontier, &mut seen);
        if next.is_empty() {
            break;
        }
        ids.extend_from_slice(&next);
        frontier = next;
    }
    assemble_cluster(graph, library, seed, &ids)
}

fn expand_frontier(graph: &RelationGraph, frontier: &[i64], seen: &mut HashSet<i64>) -> Vec<i64> {
    let mut next = Vec::new();
    for id in frontier {
        for candidate in franchise_neighbours(graph, *id) {
            if seen.insert(candidate) {
                next.push(candidate);
            }
        }
    }
    next
}

fn assemble_cluster(
    graph: &RelationGraph,
    library: &Library,
    root_id: i64,
    ids: &[i64],
) -> Option<Cluster> {
    let ordered = order_members(graph, ids);
    if ordered.is_empty() {
        return None;
    }
    let members: Vec<ClusterMember> = ordered
        .into_iter()
        .map(|(anime, relation)| ClusterMember {
            entry: library.get(anime.mal_id).cloned(),
            relation,
            anime,
        })
        .collect();
    let best_score =
        library.best_score_for(&members.iter().map(|m| m.anime.mal_id).collect::<Vec<_>>());
    let mut cluster = Cluster {
        root_id,
        name: graph
            .media(root_id)
            .map(|a| a.title.clone())
            .unwrap_or_else(|| "Unknown".into()),
        members,
        best_score,
    };
    relabel_towards_root(graph, &mut cluster);
    Some(cluster)
}

/// Assemble and order a single franchise.
fn build_cluster(graph: &RelationGraph, library: &Library, ids: &[i64]) -> Option<Cluster> {
    let ordered = order_members(graph, ids);
    if ordered.is_empty() {
        return None;
    }
    let root_id = pick_root(graph, &ordered);
    assemble_cluster(graph, library, root_id, ids)
}

/// Describe every member by its relation to the franchise root.
///
/// "Yuru Camp△ Season 2" is a sequel of the root, "Heya Camp" is a side story
/// of it - which reads far better than "whatever came before it in the list".
fn relabel_towards_root(graph: &RelationGraph, cluster: &mut Cluster) {
    let root = cluster.root_id;
    let order: Vec<i64> = cluster.members.iter().map(|m| m.anime.mal_id).collect();

    for (index, member) in cluster.members.iter_mut().enumerate() {
        if member.anime.mal_id == root {
            member.relation = RelationKind::Other;
            continue;
        }

        let label = relation_between(graph, member.anime.mal_id, root).or_else(|| {
            order
                .iter()
                .take(index)
                .find_map(|earlier| relation_between(graph, member.anime.mal_id, *earlier))
        });
        if let Some(kind) = label {
            member.relation = kind;
        }
    }
}

/// How does `target` relate to `source`?
fn relation_between(graph: &RelationGraph, target: i64, source: i64) -> Option<RelationKind> {
    for edge in graph.edges_of(source) {
        if edge.to == target {
            return Some(match edge.kind {
                RelationKind::Prequel => RelationKind::Prequel,
                RelationKind::Sequel => RelationKind::Sequel,
                RelationKind::SideStory => RelationKind::SideStory,
                RelationKind::Parent => RelationKind::Parent,
                RelationKind::SpinOff => RelationKind::SpinOff,
                RelationKind::Summary => RelationKind::Summary,
                RelationKind::Alternative => RelationKind::Alternative,
                RelationKind::Character => RelationKind::Character,
                RelationKind::Adaptation => RelationKind::Adaptation,
                RelationKind::Other => RelationKind::Other,
            });
        }
    }
    for edge in graph.edges_of(target) {
        if edge.to == source {
            return Some(match edge.kind {
                // "target has parent story source" => target is a spin-off.
                RelationKind::Parent => RelationKind::SideStory,
                // "target has prequel source" => target comes after source.
                RelationKind::Prequel => RelationKind::Sequel,
                // "target has sequel source" => source comes after target.
                RelationKind::Sequel => RelationKind::Prequel,
                RelationKind::SideStory => RelationKind::SideStory,
                RelationKind::SpinOff => RelationKind::SpinOff,
                RelationKind::Summary => RelationKind::Summary,
                RelationKind::Alternative => RelationKind::Alternative,
                RelationKind::Character => RelationKind::Character,
                RelationKind::Adaptation => RelationKind::Adaptation,
                RelationKind::Other => RelationKind::Other,
            });
        }
    }
    None
}

/// Pick the title that holds the franchise together.
///
/// The root is the member that the other titles hang off - the one with the
/// most franchise links inside the cluster. Earlier titles win ties, which
/// keeps "Yuru Camp△" as the name of its franchise rather than some
/// unrelated older title that happens to be linked to it.
fn pick_root(graph: &RelationGraph, members: &[(Anime, RelationKind)]) -> i64 {
    let set: HashSet<i64> = members.iter().map(|(a, _)| a.mal_id).collect();
    let mut best: Option<(usize, i32, u8, i64)> = None;

    for (anime, _) in members {
        let links = graph
            .edges_of(anime.mal_id)
            .iter()
            .filter(|edge| edge.kind.is_franchise() && set.contains(&edge.to))
            .count();
        let key = (
            links,
            anime.year.map(|y| -y).unwrap_or(i32::MIN),
            anime.format_rank(),
            anime.mal_id,
        );
        if best.is_none_or(|current| key > current) {
            best = Some(key);
        }
    }
    best.map(|(_, _, _, id)| id).unwrap_or_default()
}
