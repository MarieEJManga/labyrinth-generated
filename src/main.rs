use std::collections::VecDeque;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let m: usize = iter.next().unwrap().parse().unwrap();

    let grid: Vec<Vec<u8>> = (0..n)
        .map(|_| iter.next().unwrap().as_bytes().to_vec())
        .collect();

    let mut start = (0, 0);
    let mut target = (0, 0);

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == b'A' {
                start = (i, j);
            }
            if grid[i][j] == b'B' {
                target = (i, j);
            }
        }
    }

    let directions: [(isize, isize, u8); 4] = [
        (-1, 0, b'U'),
        (1, 0, b'D'),
        (0, -1, b'L'),
        (0, 1, b'R'),
    ];

    let mut visited = vec![vec![false; m]; n];
    let mut parent = vec![vec![None; m]; n];

    let mut queue = VecDeque::new();
    queue.push_back(start);
    visited[start.0][start.1] = true;

    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == target {
            break;
        }

        for &(dx, dy, direction) in &directions {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            if nx < 0 || nx >= n as isize || ny < 0 || ny >= m as isize {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            if !visited[nx][ny] && grid[nx][ny] != b'#' {
                visited[nx][ny] = true;
                parent[nx][ny] = Some(((x, y), direction));
                queue.push_back((nx, ny));
            }
        }
    }

    if !visited[target.0][target.1] {
        println!("NO");
        return;
    }

    let mut path = Vec::new();
    let mut current = target;

    while current != start {
        let (previous, direction) = parent[current.0][current.1].unwrap();
        path.push(direction);
        current = previous;
    }

    path.reverse();

    println!("YES");
    println!("{}", path.len());
    println!("{}", String::from_utf8(path).unwrap());
}
