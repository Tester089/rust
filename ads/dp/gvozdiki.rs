use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    let mut a = Vec::new();
    for word in line.split_whitespace() {
        let num: i32 = word.parse().unwrap();
        a.push(num);
    }

    a.sort_unstable();

    let mut dp = vec![0; n];
    dp[1] = a[1] - a[0];

    if n > 2 {
        dp[2] = a[2] - a[0];
    }

    for i in 3..n {
        let mut min_prev = dp[i - 1];
        if dp[i - 2] < min_prev {
            min_prev = dp[i - 2];
        }
        dp[i] = min_prev + (a[i] - a[i - 1]);
    }

    println!("{}", dp[n - 1]);
}
