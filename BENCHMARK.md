# Benchmark Analysis – CSES Labyrinth (1193)

## 1. Objective

The objective of this benchmark is to compare two shortest-path algorithms, Breadth-First Search (BFS) and A* Search, when solving the CSES Labyrinth problem.

Both algorithms find a shortest path in an unweighted grid. The benchmark evaluates their execution time under different grid sizes and obstacle configurations.

## 2. Algorithms

### Breadth-First Search (BFS)

BFS explores neighbouring cells level by level using a FIFO queue (`VecDeque`). Since every movement has equal cost, BFS guarantees a shortest path.

Time complexity: O(N × M)

Space complexity: O(N × M)

### A* Search

A* uses a priority queue (`BinaryHeap`) to select the next cell based on its estimated total cost:

f(n) = g(n) + h(n)

- g(n): Actual distance from the starting position.
- h(n): Manhattan distance to the destination.

The heuristic is admissible and consistent for a four-directional grid with equal movement costs, so A* finds an optimal path.

Time complexity: O(N × M log(N × M)) for this implementation.

Space complexity: O(N × M), excluding additional heap entries.

## 3. Benchmark Methodology

The benchmarks were implemented using the Criterion framework in Rust.

Both algorithms were executed on identical generated grids.

Six scenarios were evaluated:

- 50 × 50 open grid
- 50 × 50 grid with obstacles
- 150 × 150 open grid
- 150 × 150 grid with obstacles
- 300 × 300 open grid
- 300 × 300 grid with obstacles

The obstacle configurations were generated deterministically.

The benchmarks used `black_box` to reduce compiler optimization effects. Measurements were collected in Rust's optimized benchmark profile.

## 4. Benchmark Results

The following values represent the midpoint estimates of Criterion's reported measurement intervals.

| Grid | Scenario | BFS | A* |
|---|---|---:|---:|
| 50 × 50 | Open | 27.585 µs | 102.53 µs |
| 50 × 50 | Obstacles | 26.878 µs | 110.23 µs |
| 150 × 150 | Open | 241.18 µs | 1.1401 ms |
| 150 × 150 | Obstacles | 226.47 µs | 1.2313 ms |
| 300 × 300 | Open | 986.30 µs | 4.9630 ms |
| 300 × 300 | Obstacles | 889.56 µs | 5.0761 ms |

## 5. Interpretation of Results

BFS achieved lower execution times than A* in all six benchmark scenarios.

For the 50 × 50 open grid, BFS was approximately 3.7 times faster than A*. For the 300 × 300 grid with obstacles, BFS was approximately 5.7 times faster.

The results show that although A* uses a heuristic to guide its search towards the destination, maintaining a priority queue introduces additional computational overhead.

BFS performs particularly well in this problem because all movements have equal costs and the grid is unweighted. It can find an optimal path without requiring heuristic calculations or priority-queue operations.

The benchmark also demonstrates that algorithm performance depends on the problem structure. A* can be useful in other pathfinding environments, but its heuristic does not guarantee better execution time than BFS.

## 6. Conclusion

Based on the benchmark results, BFS is the better-performing algorithm for the tested CSES Labyrinth scenarios.

It consistently achieved lower execution times and has a simpler implementation. Therefore, BFS was selected for the final CSES submission, while A* was retained as the alternative implementation for comparison.

The results are specific to the generated benchmark grids and the tested execution environment. Further experiments with different obstacle distributions and hardware may produce different results.
