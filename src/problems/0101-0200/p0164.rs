// Created on Dec 27, 2026

pub fn run() {
    fn dfs(i: usize, p1: usize, p2: usize, memo: &mut [Vec<[i64; 10]>]) -> i64 {
        if i == 20 {
            return 1;
        }
        if memo[i][p1][p2] != -1 {
            return memo[i][p1][p2];
        }
        let limit = 9 - p1 - p2;
        let mut ans = 0;
        for j in 0..=limit {
            ans += dfs(i + 1, p2, j, memo);
        }
        memo[i][p1][p2] = ans;
        ans
    }

    let mut ans = 0;
    let mut memo = vec![vec![[-1; 10]; 10]; 20];
    for i in 1..10 {
        for j in 0..10 {
            if i + j > 9 {
                break;
            }
            ans += dfs(2, i, j, &mut memo);
        }
    }

    println!("{ans}");
}
