# CSES Labyrinth (1193)

## Problem

Find the shortest path from A to B in a grid maze.
The path must avoid walls (#) and use only four directions:
Up (U), Down (D), Left (L), and Right (R).

## Algorithms Implemented

### 1. Breadth-First Search (BFS)
- Uses a queue (`VecDeque`).
- Explores the grid level by level.
- Guarantees a shortest path in an unweighted grid.
- Time complexity: O(n * m).
- Space complexity: O(n * m).

### 2. A* Search
- Uses a priority queue (`BinaryHeap`).
- Uses Manhattan distance as its heuristic.
- Finds an optimal path with an admissible heuristic.
- Worst-case time complexity: O(n * m * log(n * m)).
- Space complexity: O(n * m).

## Testing

- 5 unit tests passed.
- 17 official CSES test cases passed.
- Tests cover direct paths, paths with turns, unreachable destinations,
  identical start and goal positions, and agreement between BFS and A*.

## Benchmarking

Criterion was used to compare BFS and A* on open and obstacle-filled
grids of different sizes.

See [BENCHMARK.md](BENCHMARK.md) for the results and interpretation.

## Conclusion

BFS performed faster than A* in all tested scenarios.
For this unweighted grid problem, BFS is the preferred solution
because it guarantees a shortest path with lower overhead.

## Technologies

- Rust
- Breadth-First Search
- A* Search
- Criterion
- CSES test framework
## CSES Submission

- Problem: Labyrinth (1193)
- Language: Rust (2021)
- Status: ACCEPTED
- Submission date: 2026-12-15
- Submission result: https://cses.fi/problemset/result/19608454/
