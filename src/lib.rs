pub mod astar;
pub mod bfs;

pub use astar::shortest_path_astar;
pub use bfs::shortest_path_bfs;

#[cfg(test)]
mod tests {
    use super::*;

    fn validate_path(
        grid: &[Vec<u8>],
        start: (usize, usize),
        goal: (usize, usize),
        path: &str,
    ) -> bool {
        let mut r = start.0;
        let mut c = start.1;

        for direction in path.bytes() {
            match direction {
                b'U' => {
                    if r == 0 {
                        return false;
                    }
                    r -= 1;
                }
                b'D' => r += 1,
                b'L' => {
                    if c == 0 {
                        return false;
                    }
                    c -= 1;
                }
                b'R' => c += 1,
                _ => return false,
            }

            if r >= grid.len() || c >= grid[0].len() || grid[r][c] == b'#' {
                return false;
            }
        }

        (r, c) == goal
    }

    #[test]
    fn test_direct_path() {
        let grid = vec![b"A.B".to_vec()];
        let start = (0, 0);
        let goal = (0, 2);

        let bfs = shortest_path_bfs(&grid, start, goal).unwrap();
        let astar = shortest_path_astar(&grid, start, goal).unwrap();

        assert_eq!(bfs.len(), 2);
        assert_eq!(astar.len(), 2);
        assert!(validate_path(&grid, start, goal, &bfs));
        assert!(validate_path(&grid, start, goal, &astar));
    }

    #[test]
    fn test_path_with_turns() {
        let grid = vec![b"A#.".to_vec(), b"...".to_vec(), b".#B".to_vec()];

        let start = (0, 0);
        let goal = (2, 2);

        let bfs = shortest_path_bfs(&grid, start, goal).unwrap();
        let astar = shortest_path_astar(&grid, start, goal).unwrap();

        assert_eq!(bfs.len(), 4);
        assert_eq!(astar.len(), 4);
        assert!(validate_path(&grid, start, goal, &bfs));
        assert!(validate_path(&grid, start, goal, &astar));
    }

    #[test]
    fn test_no_path() {
        let grid = vec![b"A#B".to_vec(), b"###".to_vec()];

        assert_eq!(shortest_path_bfs(&grid, (0, 0), (0, 2)), None);
        assert_eq!(shortest_path_astar(&grid, (0, 0), (0, 2)), None);
    }

    #[test]
    fn test_same_start_and_goal() {
        let grid = vec![b"A".to_vec()];

        assert_eq!(
            shortest_path_bfs(&grid, (0, 0), (0, 0)),
            Some(String::new())
        );

        assert_eq!(
            shortest_path_astar(&grid, (0, 0), (0, 0)),
            Some(String::new())
        );
    }

    #[test]
    fn test_both_algorithms_find_equal_lengths() {
        let grid = vec![
            b"A...".to_vec(),
            b".##.".to_vec(),
            b"....".to_vec(),
            b"##.B".to_vec(),
        ];

        let start = (0, 0);
        let goal = (3, 3);

        let bfs = shortest_path_bfs(&grid, start, goal).unwrap();
        let astar = shortest_path_astar(&grid, start, goal).unwrap();

        assert_eq!(bfs.len(), astar.len());
        assert!(validate_path(&grid, start, goal, &bfs));
        assert!(validate_path(&grid, start, goal, &astar));
    }
}
