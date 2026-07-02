use core::hint::black_box;
use criterion::{Criterion, criterion_group, criterion_main};
use meta_mission::AddressableHeap;
use meta_mission::HeapId;
use rand::{RngExt, SeedableRng};
use rand_xoshiro::Xoshiro128PlusPlus as RngEngine;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Duration;

type Weight = u32;

#[derive(Clone)]
struct WeightedGraph {
    adj_list: Vec<Vec<(HeapId, Weight)>>,
    num_nodes: usize,
}

impl WeightedGraph {
    fn from_edge_list(edges: &[(usize, usize, Weight)]) -> Self {
        let num_nodes = edges
            .iter()
            .flat_map(|(u, v, _)| [*u, *v])
            .max()
            .map_or(0, |max| max + 1);

        let mut adj_list = vec![Vec::new(); num_nodes];
        for &(u, v, w) in edges {
            adj_list[u].push((HeapId(v as u32), w));
        }

        Self {
            adj_list,
            num_nodes,
        }
    }

    fn from_file(filename: &str) -> std::io::Result<Self> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let mut edges = Vec::new();
        let mut rng = RngEngine::seed_from_u64(37);

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split_whitespace().collect();
            assert!(parts.len() == 2);
            let u = parts[0].parse().unwrap_or(0);
            let v = parts[1].parse().unwrap_or(0);
            let w: Weight = rng.random_range(1..100);
            edges.push((u, v, w));
        }

        Ok(Self::from_edge_list(&edges))
    }
}

fn dijkstra_single_source(graph: &WeightedGraph, source: HeapId) -> Vec<Option<Weight>> {
    let mut dist = vec![None; graph.num_nodes];
    let mut pq = AddressableHeap::<Weight>::new(graph.num_nodes);

    dist[source.as_usize()] = Some(0);
    pq.insert(source, 0);

    while let Some((u, d)) = pq.pop() {
        if dist[u.as_usize()].is_some_and(|current| d > current) {
            continue;
        }

        for &(v, weight) in &graph.adj_list[u.as_usize()] {
            let new_dist = d + weight;
            let should_update = dist[v.as_usize()].is_none_or(|current| new_dist < current);

            if should_update {
                dist[v.as_usize()] = Some(new_dist);
                if pq.contains(v) {
                    pq.update_priority(v, new_dist);
                } else {
                    pq.insert(v, new_dist);
                }
            }
        }
    }

    dist
}

fn all_pairs_shortest_paths(graph: &WeightedGraph) -> Vec<Vec<Option<Weight>>> {
    (0..graph.num_nodes)
        .map(|source| dijkstra_single_source(graph, HeapId(source as u32)))
        .collect()
}

// Sample data generators for testing
fn generate_random_graph(num_nodes: usize, num_edges: usize, max_weight: Weight) -> WeightedGraph {
    let mut rng = RngEngine::seed_from_u64(37);

    let mut edges = Vec::new();

    for _ in 0..num_edges {
        let u = rng.random_range(0..num_nodes);
        let v = rng.random_range(0..num_nodes);
        let w = rng.random_range(1..=max_weight);
        edges.push((u, v, w));
    }

    WeightedGraph::from_edge_list(&edges)
}

fn bench_dijkstra_all_pairs(c: &mut Criterion) {
    // Small dense graph
    let small_graph = generate_random_graph(100, 1000, 10);

    // Medium sparse graph
    let medium_graph = generate_random_graph(200, 800, 100);

    c.bench_function("dijkstra_small_dense_100_nodes", |b| {
        b.iter(|| {
            let result = all_pairs_shortest_paths(black_box(&small_graph));
            black_box(result)
        })
    });

    c.bench_function("dijkstra_medium_sparse_200_nodes", |b| {
        b.iter(|| {
            let result = all_pairs_shortest_paths(black_box(&medium_graph));
            black_box(result)
        })
    });
}

fn bio_grid_fruitfly(c: &mut Criterion) {
    let graph = WeightedGraph::from_file("benches/test_data/bio-grid-fruitfly").unwrap();
    c.bench_function("dijkstra_bio_grid_fruitfly", |b| {
        b.iter(|| black_box(dijkstra_single_source(black_box(&graph), HeapId(0))))
    });
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = bio_grid_fruitfly, bench_dijkstra_all_pairs
);
criterion_main!(benches);
