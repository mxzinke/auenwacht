//! Roads and logistics share this graph with the client. All distances are
//! measured once in centimetres, then the simulation uses integer ticks.
use crate::rules::Kind;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const DEPOT: usize = 3;

#[derive(Debug, Deserialize)]
pub struct Site {
    pub x: f32,
    pub z: f32,
    pub node: usize,
    pub kind: Option<Kind>,
    pub bonus: Option<Kind>,
}

#[derive(Deserialize)]
struct Valley {
    nodes: Vec<[f32; 2]>,
    roads: Vec<Vec<usize>>,
    sites: Vec<Site>,
}

#[derive(Serialize)]
pub struct Lane {
    pub a: usize,
    pub b: usize,
    pub length: u32,
}

#[derive(Serialize)]
pub struct Route {
    pub nodes: Vec<usize>,
    pub lanes: Vec<usize>,
    pub length: u32,
}

#[derive(Serialize)]
pub struct Network {
    #[serde(skip)]
    pub sites: Vec<Site>,
    pub nodes: Vec<[f32; 2]>,
    pub lanes: Vec<Lane>,
    pub routes: Vec<Route>,
    /// Cumulative distance on the only road that crosses the river.
    pub front: Vec<u32>,
}

fn distance([x, z]: [f32; 2], [u, v]: [f32; 2]) -> u32 {
    (((x - u).powi(2) + (z - v).powi(2)).sqrt() * 100.).round() as u32
}

impl Network {
    fn new() -> Self {
        let map: Valley = serde_json::from_str(include_str!("../valley.json")).unwrap();
        let mut lanes = Vec::new();
        let mut front = vec![0];
        let mut links = vec![Vec::new(); map.nodes.len()];
        for (r, road) in map.roads.iter().enumerate() {
            for pair in road.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let length = distance(map.nodes[a], map.nodes[b]);
                links[a].push((b, lanes.len()));
                links[b].push((a, lanes.len()));
                lanes.push(Lane { a, b, length });
                if r == 0 {
                    front.push(front.last().unwrap() + length);
                }
            }
        }
        // Single-source shortest paths. A lane can be paved by several sites,
        // but the stone is paid only once.
        let mut dist = vec![u32::MAX; links.len()];
        let mut previous = vec![None; links.len()];
        let mut seen = vec![false; links.len()];
        dist[DEPOT] = 0;
        for _ in 0..links.len() {
            let from = (0..links.len())
                .filter(|&i| !seen[i])
                .min_by_key(|&i| dist[i])
                .unwrap();
            assert_ne!(dist[from], u32::MAX, "disconnected road node {from}");
            seen[from] = true;
            for &(to, edge) in &links[from] {
                let via = dist[from] + lanes[edge].length;
                if via < dist[to] {
                    dist[to] = via;
                    previous[to] = Some((from, edge));
                }
            }
        }
        let routes = map
            .sites
            .iter()
            .map(|s| {
                let mut cursor = s.node;
                let mut nodes = vec![cursor];
                let mut edges = vec![];
                while let Some((from, edge)) = previous[cursor] {
                    cursor = from;
                    nodes.push(cursor);
                    edges.push(edge);
                }
                edges.reverse();
                nodes.reverse();
                let length = dist[s.node] + distance(map.nodes[s.node], [s.x, s.z]);
                Route {
                    nodes,
                    lanes: edges,
                    length,
                }
            })
            .collect();
        Self {
            sites: map.sites,
            nodes: map.nodes,
            lanes,
            routes,
            front,
        }
    }
}

pub fn network() -> &'static Network {
    static NET: OnceLock<Network> = OnceLock::new();
    NET.get_or_init(Network::new)
}
