# CSES Labyrinth (1193) – BFS and A* Comparison

## 1. Problem Description

**CSES Problem:** Labyrinth (1193)

**Problem link:** https://cses.fi/problemset/task/1193/

The task is to find a shortest path from a starting position `A` to a destination `B` in a grid. The grid contains open cells (`.`) and walls (`#`). Movement is allowed in four directions: up, down, left and right.

The solution must determine whether a path exists and, if it does, output the shortest path and its directions.

**CSES submission:** https://cses.fi/problemset/result/19608454/

**Result: ACCEPTED**

## 2. Project Objectives

The objectives of this project are:

- Implement two shortest-path algorithms: Breadth-First Search (BFS) and A*.
- Verify that both algorithms produce valid shortest paths.
- Test both implementations using the official CSES test cases.
- Compare their execution times using Criterion.
- Analyse how algorithm performance changes across different inputs.

## 3. Algorithms

### 3.1 Breadth-First Search (BFS)

BFS explores the grid level by level, starting from the initial position.

It uses a queue to process neighbouring cells and records the predecessor of each visited cell. Once the destination is reached, the path is reconstructed by following the predecessor information.

**Time complexity:** O(n × m)

### 3.2 A* Search

A* uses a priority queue to explore promising positions first.

It calculates a priority using:

`f(n) = g(n) + h(n)`

Where:
- `g(n)` is the cost from the starting position to the current position.
- `h(n)` is the estimated remaining distance to the destination.

The implementation uses Manhattan distance as its heuristic.

**Time complexity:** Depends on the explored search space; worst-case performance can be O(n × m log(n × m)) with a priority queue.

## 4. Project Structure

- `src/bfs.rs` – BFS implementation.
- `src/astar.rs` – A* implementation.
- `src/lib.rs` – Library modules and unit tests.
- `src/main.rs` – Main program.
- `submission.rs` – Standalone CSES submission solution.
- `benches/labyrinth.rs` – Criterion benchmarks.
- `tests/inout/` – Official CSES input and expected output files.
- `BENCHMARK.md` – Detailed benchmark results and interpretation.

## 5. Testing

The project includes:

- 5 unit tests.
- 17 official CSES test cases.
- Correctness comparisons between BFS and A*.
- Verification that both algorithms return matching shortest-path lengths.

All tests passed in the completed test run.

## 6. Benchmarking

Criterion was used to compare BFS and A* on all 17 official CSES test cases.

Each test case was loaded from the official test directory. Both algorithms were checked for correctness before their execution times were measured.

The benchmark results showed:

- BFS was faster in 13 test cases.
- A* was faster in 4 test cases.

The results demonstrate that algorithm performance can vary depending on the input, even when both algorithms solve the same shortest-path problem.

For the complete timing table, methodology and interpretation, see [BENCHMARK.md](BENCHMARK.md).

## 7. Conclusion

Both BFS and A* successfully solve the Labyrinth problem by finding a shortest path.

BFS performed faster in most of the official test cases, while A* performed faster in four cases. This demonstrates that theoretical algorithm properties alone do not always predict practical execution time.

Benchmarking across official test cases provides a more realistic comparison of algorithm performance.

## 8. Technologies

- Rust
- Cargo
- Criterion
- CSES Problem Set

## 9. References

- CSES Labyrinth Problem: https://cses.fi/problemset/task/1193/
- Accepted CSES Submission: https://cses.fi/problemset/result/19608454/
- Benchmark Report: [BENCHMARK.md](BENCHMARK.md)
