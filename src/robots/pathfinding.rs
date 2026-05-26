use std::collections::{HashMap, VecDeque};

use crate::map::Tile;

/// BFS pathfinding on the known map, with fallback to shared map for unknown tiles.
/// Returns the next step to take toward `goal`, or None if unreachable.
pub fn next_step_toward(
    known: &Vec<Vec<Option<Tile>>>,
    from: (usize, usize),
    goal: (usize, usize),
    width: usize,
    height: usize,
    state: Option<&crate::simulation::SharedState>,
) -> Option<(usize, usize)> {
    if from == goal {
        return None;
    }

    let mut queue = VecDeque::new();
    let mut came_from: HashMap<(usize, usize), (usize, usize)> = HashMap::new();

    queue.push_back(from);
    came_from.insert(from, from);

    while let Some(current) = queue.pop_front() {
        if current == goal {
            // Reconstruct path back to the first step
            let mut step = goal;
            while came_from[&step] != from {
                step = came_from[&step];
            }
            return Some(step);
        }

        for neighbor in neighbors(current, width, height) {
            if came_from.contains_key(&neighbor) {
                continue;
            }

            // Check passability: use known info, or fall back to shared state
            let passable = if let Some(tile) = known[neighbor.0][neighbor.1].as_ref() {
                tile.is_walkable()
            } else if let Some(s) = state {
                let state_lock = s.lock().unwrap();
                state_lock.map.get(neighbor.0, neighbor.1).is_walkable()
            } else {
                true // No state available, assume passable
            };

            if passable {
                came_from.insert(neighbor, current);
                queue.push_back(neighbor);
            }
        }
    }
    None
}

fn neighbors(pos: (usize, usize), width: usize, height: usize) -> Vec<(usize, usize)> {
    let (x, y) = pos;
    let mut result = Vec::with_capacity(4);
    if x > 0 {
        result.push((x - 1, y));
    }
    if x + 1 < width {
        result.push((x + 1, y));
    }
    if y > 0 {
        result.push((x, y - 1));
    }
    if y + 1 < height {
        result.push((x, y + 1));
    }
    result
}
