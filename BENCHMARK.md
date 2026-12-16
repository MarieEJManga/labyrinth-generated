
# Labyrinth (CSES 1193) – Benchmark Analysis

## 1. Objective

The objective of this benchmark is to compare two shortest-path algorithms for the CSES Labyrinth problem:

- Breadth-First Search (BFS)
- A* Search using Manhattan distance as its heuristic

Both algorithms find a shortest path from A to B in an unweighted grid.

The comparison examines their execution times using the same official CSES test inputs.

## 2. Algorithms

### Breadth-First Search (BFS)

BFS explores the grid level by level using a FIFO queue (`VecDeque`).

- Time complexity: O(n * m)
- Space complexity: O(n * m)
- Guarantees a shortest path in an unweighted grid.

### A* Search

A* uses a priority queue (`BinaryHeap`) and Manhattan distance as its heuristic.

- Worst-case time complexity: O(n * m * log(n * m))
- Space complexity: O(n * m)
- Finds an optimal path when using an admissible heuristic.

## 3. Benchmark Methodology

Criterion.rs was used to measure execution times.

The benchmark uses the 17 official CSES test input files downloaded into `tests/inout`.

For each test case:

1. The input file is loaded before benchmarking.
2. The grid, starting position and destination are extracted.
3. BFS and A* are executed on exactly the same grid.
4. Their returned path lengths are compared to verify that both algorithms find equally short paths.
5. Criterion measures the execution time of each algorithm separately.

Each benchmark uses 100 samples. The measurement time for official test cases 16 and 17 was increased to 10 seconds because of their longer execution times.

Input parsing and file loading are excluded from the measured algorithm execution.

## 4. Results: Official CSES Test Cases

The following table shows the middle time estimate reported by Criterion for each algorithm.

| Test case | BFS | A* | Faster |
|---|---:|---:|---|
| 1 | 271.92 ns | 293.46 ns | BFS |
| 2 | 762.48 ns | 1.6731 µs | BFS |
| 3 | 486.25 ns | 449.32 ns | A* |
| 4 | 367.16 ns | 300.22 ns | A* |
| 5 | 547.93 ns | 510.01 ns | A* |
| 6 | 26.272 ms | 34.660 ms | BFS |
| 7 | 40.135 ms | 35.521 ms | A* |
| 8 | 30.300 ms | 31.786 ms | BFS |
| 9 | 39.509 ms | 47.151 ms | BFS |
| 10 | 35.655 ms | 41.546 ms | BFS |
| 11 | 73.514 µs | 95.583 µs | BFS |
| 12 | 20.397 µs | 26.780 µs | BFS |
| 13 | 19.923 ms | 23.550 ms | BFS |
| 14 | 87.391 ns | 95.645 ns | BFS |
| 15 | 94.302 ns | 97.660 ns | BFS |
| 16 | 41.315 ms | 82.332 ms | BFS |
| 17 | 45.727 ms | 95.814 ms | BFS |

## 5. Interpretation

BFS was faster in 13 of the 17 official test cases, while A* was faster in 4 cases.

A* performed better on test cases 3, 4, 5 and 7. This shows that its heuristic can be beneficial for certain grid configurations.

However, BFS performed better on most of the test cases. The difference was particularly noticeable in test cases 16 and 17.

For test case 16:
- BFS: 41.315 ms
- A*: 82.332 ms

For test case 17:
- BFS: 45.727 ms
- A*: 95.814 ms

The results suggest that the priority-queue operations and heuristic calculations in A* can introduce additional overhead. In these test cases, this overhead outweighed the benefit of heuristic guidance.

The very small test cases also produced execution times in the nanosecond range. Differences at this scale should be interpreted cautiously because measurement overhead and system noise can have a noticeable influence.

Criterion also reported some outliers, so individual timing differences should not automatically be interpreted as statistically significant.

## 6. Additional Synthetic Benchmark

An additional experiment was performed using generated open and obstacle-filled grids of different sizes.

| Grid size | Type | BFS | A* |
|---|---|---:|---:|
| 50 x 50 | Open | 27.585 µs | 102.53 µs |
| 50 x 50 | Obstacles | 26.878 µs | 110.23 µs |
| 150 x 150 | Open | 241.18 µs | 1.1401 ms |
| 150 x 150 | Obstacles | 226.47 µs | 1.2313 ms |
| 300 x 300 | Open | 986.30 µs | 4.9630 ms |
| 300 x 300 | Obstacles | 889.56 µs | 5.0761 ms |

BFS was faster in all six synthetic benchmark scenarios.

This experiment provides an additional comparison across controlled grid sizes, while the official CSES benchmark provides measurements using the actual problem test inputs.

## 7. Conclusion

Both BFS and A* correctly find shortest paths in the tested unweighted grids.

The official test-case benchmark shows that BFS was faster in 13 out of 17 cases, while A* was faster in 4 cases.

The synthetic benchmark also showed consistently lower execution times for BFS.

BFS is therefore the preferred algorithm for the CSES Labyrinth problem because it guarantees a shortest path with O(n * m) time complexity and generally lower execution overhead in these experiments.

The results demonstrate why benchmarking algorithms with different input cases is important: an algorithm's performance can vary depending on the structure and size of the input.
