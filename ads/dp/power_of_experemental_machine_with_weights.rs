use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let inf: isize = 999_999_999;
    let mut dp = vec![inf; n + 1];

    dp[1] = 0;

    for i in 1..n {
        if dp[i] == inf {
            continue;
        }

        if i + 2 <= n && dp[i] + 1 < dp[i + 2] {
            dp[i + 2] = dp[i] + 1;
        }

        if i + 3 <= n && dp[i] + 1 < dp[i + 3] {
            dp[i + 3] = dp[i] + 1;
        }

        if i * 2 <= n && dp[i] + 5 < dp[i * 2] {
            dp[i * 2] = dp[i] + 5;
        }
    }

    dp[n] = if dp[n] == inf { -1 } else { dp[n] };
    println!("{}", dp[n]);
}
