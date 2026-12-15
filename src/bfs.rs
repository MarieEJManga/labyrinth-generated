use std::collections::VecDeque;

pub fn shortest_path_bfs(
    grid: &[Vec<u8>],
    start: (usize, usize),
    goal: (usize, usize),
) -> Option<String> {
    let n = grid.len();
    let m = grid[0].len();

    let mut visited = vec![vec![false; m]; n];
    let mut parent = vec![vec![None; m]; n];

    let directions: [(isize, isize, u8); 4] =
        [(-1, 0, b'U'), (1, 0, b'D'), (0, -1, b'L'), (0, 1, b'R')];

    let mut queue = VecDeque::new();

    queue.push_back(start);
    visited[start.0][start.1] = true;

    while let Some((r, c)) = queue.pop_front() {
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

            if grid[nr][nc] == b'#' || visited[nr][nc] {
                continue;
            }

            visited[nr][nc] = true;
            parent[nr][nc] = Some(((r, c), direction));

            queue.push_back((nr, nc));
        }
    }

    reconstruct_path(start, goal, &parent)
}

pub(crate) fn reconstruct_path(
    start: (usize, usize),
    goal: (usize, usize),
    parent: &[Vec<Option<((usize, usize), u8)>>],
) -> Option<String> {
    if start == goal {
        return Some(String::new());
    }

    let mut current = goal;
    let mut path = Vec::new();

    while current != start {
        let ((pr, pc), direction) = parent[current.0][current.1]?;
        path.push(direction);
        current = (pr, pc);
    }

    path.reverse();

    Some(String::from_utf8(path).unwrap())
}
