use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut w = vec![0; n];
    let mut l = vec![0; n];
    let mut h = vec![0; n];

    for i in 0..n {
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();

        let mut nums = Vec::new();
        for word in line.split_whitespace() {
            let num: i32 = word.parse().unwrap();
            nums.push(num);
        }

        w[i] = nums[0];
        l[i] = nums[1];
        h[i] = nums[2];
    }

    for _i in 0..n {
        for j in 0..n - 1 {
            if w[j] > w[j + 1] {
                let temp_w = w[j];
                w[j] = w[j + 1];
                w[j + 1] = temp_w;

                let temp_l = l[j];
                l[j] = l[j + 1];
                l[j + 1] = temp_l;

                let temp_h = h[j];
                h[j] = h[j + 1];
                h[j + 1] = temp_h;
            }
        }
    }

    let mut dp = vec![0; n];
    for i in 0..n {
        dp[i] = h[i];
    }

    for i in 1..n {
        for j in 0..i {
            if w[j] < w[i] && l[j] < l[i] {
                if dp[j] + h[i] > dp[i] {
                    dp[i] = dp[j] + h[i];
                }
            }
        }
    }

    let mut ans = 0;
    for i in 0..n {
        if dp[i] > ans {
            ans = dp[i];
        }
    }

    println!("{}", ans);
}