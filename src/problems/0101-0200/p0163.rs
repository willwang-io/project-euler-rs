// Created on Dec 27, 2026

#[derive(Debug, Copy, Clone)]
struct Line {
    a: i64,
    b: i64,
    c: i64,
}

impl Line {
    fn new(a: i64, b: i64, c: i64) -> Self {
        Self { a, b, c }
    }

    fn det(&self, other: &Self) -> i64 {
        self.a * other.b - self.b * other.a
    }

    fn intersect(&self, other: &Self) -> Option<(i64, i64, i64)> {
        let d = self.det(other);
        if d == 0 {
            return None;
        }

        let x = self.c * other.b - self.b * other.c;
        let y = self.a * other.c - self.c * other.a;

        if d < 0 {
            Some((-x, -y, -d))
        } else {
            Some((x, y, d))
        }
    }

    fn is_concurrent(&self, second: &Self, third: &Self) -> bool {
        self.intersect(second)
            .is_some_and(|(x, y, d)| third.a * x + third.b * y == third.c * d)
    }
}

fn solve(n: i64) -> i64 {
    let mut lines: Vec<Line> = Vec::with_capacity(9 * n as usize - 3);
    for i in 0..n {
        lines.push(Line::new(1, 0, i));
        lines.push(Line::new(0, 1, i));
        lines.push(Line::new(1, 1, i + 1));
    }
    for i in 1 - n..n {
        lines.push(Line::new(1, -1, i));
    }
    for i in 1..2 * n {
        lines.push(Line::new(2, 1, i));
        lines.push(Line::new(1, 2, i));
    }

    let is_inside = |(x, y, d): (i64, i64, i64)| -> bool { x >= 0 && y >= 0 && x + y <= n * d };

    let m = lines.len();
    let mut ans = 0;

    for i in 0..m {
        for j in i + 1..m {
            let Some(p) = lines[i].intersect(&lines[j]) else {
                continue;
            };
            for k in j + 1..m {
                let Some(q) = lines[j].intersect(&lines[k]) else {
                    continue;
                };

                let Some(r) = lines[i].intersect(&lines[k]) else {
                    continue;
                };

                if lines[i].is_concurrent(&lines[j], &lines[k]) {
                    continue;
                }

                if is_inside(p) && is_inside(q) && is_inside(r) {
                    ans += 1;
                }
            }
        }
    }

    ans
}

pub fn run() {
    println!("{}", solve(36));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(16, solve(1));
        assert_eq!(104, solve(2));
    }
}
