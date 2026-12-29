use std::collections::HashMap;
use std::io::{self, BufRead};

// TODO (what-is-graph-db): implement per the lesson description.

fn main() {
    let stdin = io::stdin();

    let mut source_node_counts = HashMap::new();
    let mut target_node_counts = HashMap::new();

    for line in stdin.lock().lines() {
        let l = line.unwrap();
        if l.is_empty() {
            continue;
        }

        let mut parts = l.split_whitespace();

        match parts.next() {
            Some("EDGE") => {
                if let (Some(src), Some(dst)) = (parts.next(), parts.next()) {
                    *source_node_counts.entry(src.to_string()).or_insert(0) += 1;
                    *target_node_counts.entry(dst.to_string()).or_insert(0) += 1;
                }
            }
            Some("COUNT") => {
                let total: usize = source_node_counts.values().sum();
                println!("{}", total);
            }
            Some("OUT") => {
                if let Some(node) = parts.next() {
                    let as_source = source_node_counts.get(node).copied().unwrap_or(0);
                    println!("{}", as_source);
                }
            }
            _ => {}
        }
    }
}
