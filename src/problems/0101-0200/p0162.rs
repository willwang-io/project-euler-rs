// Created on Dec 25, 2026

fn solve(n: usize) -> i64 {
    let mut dp = vec![[0i64; 8]; n];
    dp[0][7] = 1;

    for i in 1..n {
        for mask in 0..8 {
            let mut ans = 0;
            for b in 0..16 {
                let next_mask = match b {
                    0 => 1 | mask,
                    1 => 2 | mask,
                    10 => 4 | mask,
                    _ => mask,
                };
                ans += dp[i - 1][next_mask];
            }
            dp[i][mask] = ans;
        }
    }

    let mut ans = 0;
    for len in 3..=n {
        for j in 1..16 {
            let mask = match j {
                1 => 2,
                10 => 4,
                _ => 0,
            };
            ans += dp[len - 1][mask];
        }
    }
    ans
}

pub fn run() {
    println!("{:X}", solve(16));
}
