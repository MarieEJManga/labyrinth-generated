use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use labyrinth_generated::{shortest_path_astar, shortest_path_bfs};

fn generate_grid(n: usize, m: usize, obstacles: bool) -> Vec<Vec<u8>> {
    let mut grid = vec![vec![b'.'; m]; n];

    if obstacles {
        for r in 1..n {
            for c in 0..m - 1 {
                if (r * 31 + c * 17) % 11 == 0 {
                    grid[r][c] = b'#';
                }
            }
        }
    }

    grid[0][0] = b'A';
    grid[n - 1][m - 1] = b'B';

    grid
}

fn benchmark_algorithms(c: &mut Criterion) {
    let sizes = [50, 150, 300];

    for &size in &sizes {
        for &obstacles in &[false, true] {
            let grid = generate_grid(size, size, obstacles);

            let start = (0, 0);
            let goal = (size - 1, size - 1);

            let scenario = if obstacles { "with_obstacles" } else { "open" };

            let mut group = c.benchmark_group(format!("{}_{}x{}", scenario, size, size));

            group.bench_function(BenchmarkId::new("BFS", size), |b| {
                b.iter(|| shortest_path_bfs(black_box(&grid), black_box(start), black_box(goal)));
            });

            group.bench_function(BenchmarkId::new("A_star", size), |b| {
                b.iter(|| shortest_path_astar(black_box(&grid), black_box(start), black_box(goal)));
            });

            group.finish();
        }
    }
}

criterion_group!(benches, benchmark_algorithms);
criterion_main!(benches);
