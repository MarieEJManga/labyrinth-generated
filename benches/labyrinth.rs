use criterion::{black_box, criterion_group, criterion_main, Criterion};
use labyrinth_generated::{shortest_path_astar, shortest_path_bfs};
use std::fs;
use std::path::Path;
use std::time::Duration;

fn load_test_cases() -> Vec<(String, Vec<Vec<u8>>, (usize, usize), (usize, usize))> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("inout");

    let mut files: Vec<_> = fs::read_dir(directory)
        .expect("Could not read official test directory")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "in"))
        .collect();

    files.sort_by_key(|path| {
        path.file_stem()
            .unwrap()
            .to_string_lossy()
            .parse::<usize>()
            .unwrap()
    });

    files
        .into_iter()
        .map(|path| {
            let input = fs::read_to_string(&path).expect("Could not read test input");

            let mut iter = input.split_whitespace();

            let n: usize = iter.next().unwrap().parse().unwrap();
            let m: usize = iter.next().unwrap().parse().unwrap();

            let grid: Vec<Vec<u8>> = (0..n)
                .map(|_| iter.next().unwrap().as_bytes().to_vec())
                .collect();

            let mut start = None;
            let mut goal = None;

            for r in 0..n {
                for c in 0..m {
                    match grid[r][c] {
                        b'A' => start = Some((r, c)),
                        b'B' => goal = Some((r, c)),
                        _ => {}
                    }
                }
            }

            let test_name = path.file_stem().unwrap().to_string_lossy().to_string();

            (
                test_name,
                grid,
                start.expect("Missing A"),
                goal.expect("Missing B"),
            )
        })
        .collect()
}

fn benchmark_official_tests(c: &mut Criterion) {
    let test_cases = load_test_cases();

    for (test_name, grid, start, goal) in test_cases {
        // Verify that both algorithms return equally short paths.
        let bfs_result = shortest_path_bfs(&grid, start, goal);
        let astar_result = shortest_path_astar(&grid, start, goal);

        assert_eq!(
            bfs_result.as_ref().map(|p| p.len()),
            astar_result.as_ref().map(|p| p.len()),
            "BFS and A* disagree on test case {}",
            test_name
        );

        let mut group = c.benchmark_group(format!("official_test_{}", test_name));

        // Give the two largest benchmark cases more measurement time.
        if test_name == "16" || test_name == "17" {
            group.measurement_time(Duration::from_secs(10));
        }

        group.bench_function("BFS", |b| {
            b.iter(|| shortest_path_bfs(black_box(&grid), black_box(start), black_box(goal)));
        });

        group.bench_function("A_star", |b| {
            b.iter(|| shortest_path_astar(black_box(&grid), black_box(start), black_box(goal)));
        });

        group.finish();
    }
}

criterion_group!(benches, benchmark_official_tests);
criterion_main!(benches);
