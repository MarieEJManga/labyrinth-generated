use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::bfs::reconstruct_path;

fn heuristic(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

pub fn shortest_path_astar(
    grid: &[Vec<u8>],
    start: (usize, usize),
    goal: (usize, usize),
) -> Option<String> {
    let n = grid.len();
    let m = grid[0].len();

    let mut distance = vec![vec![usize::MAX; m]; n];
    let mut parent = vec![vec![None; m]; n];

    let directions: [(isize, isize, u8); 4] =
        [(-1, 0, b'U'), (1, 0, b'D'), (0, -1, b'L'), (0, 1, b'R')];

    let mut heap = BinaryHeap::new();

    distance[start.0][start.1] = 0;

    heap.push(Reverse((heuristic(start, goal), 0usize, start.0, start.1)));

    while let Some(Reverse((_f, g, r, c))) = heap.pop() {
        if g != distance[r][c] {
            continue;
        }

        if (r, c) == goal {
            break;
        }

        for &(dr, dc, direction) in &directions {
            let nr = r as isize + dr;
            let nc = c as isize + dc;

            if nr < 0 || nc < 0 || nr >= n as isize || nc >= m as isize {
                continue;
            }

            let nr = nr as usize;
            let nc = nc as usize;

            if grid[nr][nc] == b'#' {
                continue;
            }

            let new_g = g + 1;

            if new_g < distance[nr][nc] {
                distance[nr][nc] = new_g;
                parent[nr][nc] = Some(((r, c), direction));

                let f = new_g + heuristic((nr, nc), goal);

                heap.push(Reverse((f, new_g, nr, nc)));
            }
        }
    }

    reconstruct_path(start, goal, &parent)
}
