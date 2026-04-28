use dcore::{models::TileType, resources::TileMap};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

fn neighbors(x: usize, y: usize, width: usize, height: usize) -> Vec<(usize, usize)> {
    let mut n = Vec::new();
    if x > 0 {
        n.push((x - 1, y));
    }
    if y > 0 {
        n.push((x, y - 1));
    }
    if x + 1 < width {
        n.push((x + 1, y));
    }
    if y + 1 < height {
        n.push((x, y + 1));
    }
    n
}

// BFS flood fill algorithm to see if theres a valid path from door position to core posiiton
pub fn door_to_core(map: &TileMap, door: (usize, usize), core: (usize, usize)) -> bool {
    let mut visited = vec![false; map.width * map.height];
    let mut queue = VecDeque::new();
    queue.push_back(door);

    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == core {
            return true;
        }
        if visited[map.index(x, y)] {
            continue;
        }
        visited[map.index(x, y)] = true;

        for (nx, ny) in neighbors(x, y, map.width, map.height) {
            if !visited[map.index(nx, ny)] {
                if let Some(tile) = map.get(nx, ny) {
                    if tile.kind == TileType::Door || tile.kind == TileType::Floor {
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
    }
    false
}

fn heuristic(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

// A* alg for pathfinding on tilemap
pub fn pathfinding(
    map: &TileMap,
    entity: (usize, usize),
    interest: (usize, usize),
) -> Option<Vec<(usize, usize)>> {
    let mut open: BinaryHeap<Reverse<(usize, (usize, usize))>> = BinaryHeap::new();
    let mut g_score: HashMap<(usize, usize), usize> = HashMap::new();
    let mut reconstruct: HashMap<(usize, usize), (usize, usize)> = HashMap::new();

    g_score.insert(entity, 0);
    open.push(Reverse((heuristic(entity, interest), entity)));

    // Pop cheapest
    while let Some(Reverse((_, pos))) = open.pop() {
        // If interest, reconstruct and return path
        if pos == interest {
            let mut path = vec![pos];
            let mut node = pos;
            while let Some(&prev) = reconstruct.get(&node) {
                path.push(prev);
                node = prev;
            }
            path.reverse();
            return Some(path);
        }
        // For each walkable neighbor
        for (nx, ny) in neighbors(pos.0, pos.1, map.width, map.height) {
            if let Some(tile) = map.get(nx, ny) {
                if tile.kind != TileType::Floor && tile.kind != TileType::Door {
                    continue;
                }
                // g_score is parent's cost + 1 step
                let new_g = g_score[&pos] + 1;
                let h_score = heuristic((nx, ny), interest);
                let f_score = new_g + h_score;
                // Only update if this path is cheaper than any previous
                if new_g < *g_score.get(&(nx, ny)).unwrap_or(&usize::MAX) {
                    g_score.insert((nx, ny), new_g);
                    reconstruct.insert((nx, ny), pos);
                    open.push(Reverse((f_score, (nx, ny))));
                }
            }
        }
    }
    None
}

// Checks if new selected spot is a valid location on the front wall
pub fn wall_checker(map: &TileMap, selected: (usize, usize), core: (usize, usize)) -> bool {
    // New spot is on the front wall
    if selected.1 != 0 {
        return false;
    }

    // New spot is not directly above the core
    if selected.0 == core.0 {
        return false;
    }

    // Tile below new entrance must be walkable floor
    if !map
        .get(selected.0, selected.1 + 1)
        .map(|t| t.kind == TileType::Floor)
        .unwrap_or(false)
    {
        return false;
    }

    // New spot is reachable from core
    if !door_to_core(map, selected, core) {
        return false;
    }

    true
}

// Checks if selected dig spot is valid
pub fn dig_valid(map: &TileMap, selected: (i32, i32)) -> bool {
    // If at the top wall false
    if (selected.1 <= 0) { return false; }

    // If its nore or not a wall false
    let sel_tile = map.get(selected.0 as usize, selected.1 as usize);
    match sel_tile {
        None => return false,
        Some(sel) if sel.kind != TileType::Wall => return false,
        _ => {}
    }

    true
}