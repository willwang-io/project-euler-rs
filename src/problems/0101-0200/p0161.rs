// Created on Nov 14, 2026

type Piece = [(isize, isize); 3];

pub fn solve(mut n: usize, mut m: usize) -> i64 {
    if m > n {
        (n, m) = (m, n);
    }

    fn piece_mask(p: usize, n: usize, m: usize, piece: &Piece) -> Option<usize> {
        let (r, c) = (p / m, p % m);
        let mut bits = 0;

        for &(dr, dc) in piece {
            let nr = r.checked_add_signed(dr)?;
            let nc = c.checked_add_signed(dc)?;

            if nr >= n || nc >= m {
                return None;
            }

            let offset = nr * m + nc - p;
            bits |= 1 << offset;
        }

        Some(bits)
    }

    fn dfs(
        p: usize,
        mask: usize,
        n: usize,
        m: usize,
        pieces: &[Piece; 6],
        memo: &mut [Vec<i64>],
    ) -> i64 {
        if p == n * m {
            return if mask == 0 { 1 } else { 0 };
        }
        if memo[p][mask] != -1 {
            return memo[p][mask];
        }
        let mut ans = 0;
        for piece in pieces {
            let Some(bits) = piece_mask(p, n, m, piece) else {
                continue;
            };

            if mask & bits != 0 {
                continue;
            }

            let next_mask = mask | bits;
            let shift = next_mask.trailing_ones() as usize;

            ans += dfs(p + shift, next_mask >> shift, n, m, pieces, memo);
        }

        memo[p][mask] = ans;
        ans
    }

    let pieces: [Piece; 6] = [
        [(0, 0), (0, 1), (0, 2)],
        [(0, 0), (1, 0), (2, 0)],
        [(0, 0), (0, 1), (1, 0)],
        [(0, 0), (0, 1), (1, 1)],
        [(0, 0), (1, 0), (1, 1)],
        [(0, 0), (1, -1), (1, 0)],
    ];
    let mut memo = vec![vec![-1; 1 << (2 * m)]; n * m];
    dfs(0, 0, n, m, &pieces, &mut memo)
}

pub fn run() {
    let ans = solve(9, 12);
    println!("{ans}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(41, solve(9, 2));
    }
}
