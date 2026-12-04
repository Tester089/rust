use std::io;
use std::io::Read;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut nm = Vec::new();

    for word in input.split_whitespace() {
        let num: usize = word.parse().unwrap();
        nm.push(num);
    }
    let n = nm[0];
    let m = nm[1];

    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let mut tokens = text.split_whitespace();

    let mut grid = vec![vec![0i32; m]; n];
    for i in 0..n {
        for j in 0..m {
            grid[i][j] = tokens.next().unwrap().parse().unwrap();
        }
    }

    let inf: i32 = 999_999_999;
    let mut dp = vec![vec![inf; m]; n];

    if grid[0][0] != -1 {
        dp[0][0] = grid[0][0];
    }

    for i in 0..n {
        for j in 0..m {
            if (i == 0 && j == 0) || grid[i][j] == -1 {
                continue;
            }

            let mut min_prev = inf;
            if i > 0 {
                min_prev = min_prev.min(dp[i - 1][j]);
            }

            if j > 0 {
                min_prev = min_prev.min(dp[i][j - 1]);
            }

            if min_prev != inf {
                dp[i][j] = min_prev + grid[i][j];
            }
        }
    }

    dp[n - 1][m - 1] = if dp[n - 1][m - 1] == inf {
        -1
    } else {
        dp[n - 1][m - 1]
    };
    println!("{}", dp[n - 1][m - 1]);
}
