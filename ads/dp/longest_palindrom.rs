use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let mut s = Vec::new();
    for c in input.trim().chars() {
        s.push(c);
    }

    let n = s.len();
    if n == 0 {
        println!("0");
        return;
    }

    let mut dp = vec![vec![0; n]; n];

    for i in 0..n {
        dp[i][i] = 1;
    }

    for length in 2..=n {
        for l in 0..=n - length {
            let r = l + length - 1;
            if s[l] == s[r] {
                if length == 2 {
                    dp[l][r] = 2;
                } else {
                    dp[l][r] = dp[l + 1][r - 1] + 2;
                }
            } else {
                let mut best = dp[l + 1][r];
                if dp[l][r - 1] > best {
                    best = dp[l][r - 1];
                }
                dp[l][r] = best;
            }
        }
    }

    println!("{}", dp[0][n - 1]);
    let mut left_half = Vec::new();
    let mut middle = Vec::new();
    let mut l = 0;
    let mut r = n - 1;

    while l <= r {
        if l == r {
            middle.push(s[l]);
            break;
        }
        if s[l] == s[r] {
            left_half.push(s[l]);
            if l + 1 > r - 1 {
                break;
            }
            l += 1;
            r -= 1;
        } else {
            if dp[l + 1][r] >= dp[l][r - 1] {
                l += 1;
            } else {
                r -= 1;
            }
        }
    }

    for i in 0..left_half.len() {
        print!("{}", left_half[i]);
    }
    for i in 0..middle.len() {
        print!("{}", middle[i]);
    }
    for i in (0..left_half.len()).rev() {
        print!("{}", left_half[i]);
    }
    println!();
}
