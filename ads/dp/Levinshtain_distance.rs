use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    for _step in 0..n {
        let mut line1 = String::new();
        io::stdin().read_line(&mut line1).unwrap();
        let mut s1 = Vec::new();
        for c in line1.trim().chars() {
            s1.push(c);
        }

        let mut line2 = String::new();
        io::stdin().read_line(&mut line2).unwrap();
        let mut s2 = Vec::new();
        for c in line2.trim().chars() {
            s2.push(c);
        }

        let len1 = s1.len();
        let len2 = s2.len();

        let mut dp = vec![vec![0; len2 + 1]; len1 + 1];

        for i in 0..=len1 {
            dp[i][0] = i;
        }
        for j in 0..len2 {
            dp[0][j] = j;
        }

        for i in 1..=len1 {
            for j in 1..=len2 {
                let mut cost = 1;
                if s1[i - 1] == s2[j - 1] {
                    cost = 0;
                }

                let mut min_val = dp[i - 1][j] + 1;
                if dp[i][j - 1] + 1 < min_val {
                    min_val = dp[i][j - 1] + 1;
                }
                if dp[i - 1][j - 1] + cost < min_val {
                    min_val = dp[i - 1][j - 1] + cost;
                }

                dp[i][j] = min_val;

                if i > 1 && j > 1 {
                    if s1[i - 1] == s2[j - 2] && s1[i - 2] == s2[j - 1] {
                        if dp[i - 2][j - 2] + 1 < dp[i][j] {
                            dp[i][j] = dp[i - 2][j - 2] + 1;
                        }
                    }
                }
            }
        }

        // for i in 0..=len1 {
        //     println!("{:?}", dp[i]);
        // }
        println!("{}", dp[len1][len2]);
    }
}
