use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();

    let mut nums = Vec::new();
    for word in line.split_whitespace() {
        let num: usize = word.parse().unwrap();
        nums.push(num);
    }

    let n = nums[0];
    let m = nums[1];

    let mut dp = vec![vec![0; m]; n];

    for i in 0..n {
        for j in 0..m {
            for x in 0..i {
                if dp[x][j] == 0 {
                    dp[i][j] = 1;
                }
            }

            for y in 0..j {
                if dp[i][y] == 0 {
                    dp[i][j] = 1;
                }
            }

            let mut k = 1;
            while i >= k && j >= k {
                if dp[i - k][j - k] == 0 {
                    dp[i][j] = 1;
                }
                k += 1;
            }
        }
    }

    //

    let answer = if dp[n - 1][m - 1] == 1 { "1" } else { "2" };
    println!("{}", answer);
}
