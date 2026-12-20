// Exact counts for widths two through seven. No external crates.
use std::{env, fs};

const N: usize = 210;

// Decimal limbs in increasing order. Every addition checks the final carry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Count([u32; 20]);
impl Count {
    fn small(n: u32) -> Self {
        let mut x = Self::default();
        x.0[0] = n;
        x
    }
    fn add(&mut self, y: Self) {
        let mut carry = 0;
        for (x, b) in self.0.iter_mut().zip(y.0) {
            let s = *x + b + carry;
            *x = s % 1_000_000_000;
            carry = s / 1_000_000_000;
        }
        assert_eq!(carry, 0);
    }
    fn decimal(self) -> String {
        let s: String = self.0.iter().rev().map(|x| format!("{x:09}")).collect();
        if self == Count::default() {
            "0".into()
        } else {
            s.trim_start_matches('0').into()
        }
    }
}

// Direct test on all cells in each of the four directions, without row states.
fn legal(bits: usize, h: i32, w: i32) -> bool {
    let cell = |r: i32, j: i32| (bits >> (r * w + j)) & 1;
    for r in 0..h {
        for j in 0..w {
            for (dr, dj) in [(0, 1), (1, 0), (1, 1), (1, -1)] {
                if r + 2 * dr < h
                    && (0..w).contains(&(j + 2 * dj))
                    && cell(r, j) == cell(r + 2 * dr, j + 2 * dj)
                    && cell(r, j) != cell(r + dr, j + dj)
                {
                    return false;
                }
            }
        }
    }
    true
}

fn choose(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }
    (1..=k).fold(1, |v, j| v * (n + 1 - j) / j)
}

fn exhaustive(h: usize, w: usize) -> u32 {
    let mut total = 0;
    let mut freq = [[0usize; 10]; 10];
    for bits in 0..1usize << (h * w) {
        if !legal(bits, h as i32, w as i32) {
            continue;
        }
        total += 1;
        if w == 2 {
            let changes = |c| {
                (1..h)
                    .filter(|&i| ((bits ^ (bits >> 2)) >> (2 * (i - 1) + c)) & 1usize != 0)
                    .count()
            };
            freq[changes(0usize)][changes(1usize)] += 1;
        }
    }
    if w == 2 && h > 0 {
        for (i, row) in freq.iter().enumerate().take(h) {
            for (j, &f) in row.iter().enumerate().take(h) {
                assert_eq!(f, 4 * choose(h - i, i) * choose(h - j, j));
            }
        }
    }
    total
}

// Use all pairs of horizontally legal rows. Check the six classes separately.
fn class(a: usize, b: usize) -> usize {
    let flip = |x: usize| x.reverse_bits() >> (usize::BITS - 3);
    let (u, v) = [
        (a, b),
        (7 - a, 7 - b),
        (flip(a), flip(b)),
        (7 - flip(a), 7 - flip(b)),
    ]
    .into_iter()
    .min()
    .unwrap();
    match (u, v) {
        (0, 0) => 0,
        (0, 1) | (1, 1) => 1,
        (1, 3) => 2,
        (0, 3) => 3,
        (0, 7) | (1, 0) | (1, 7) => 4,
        (1, 4) | (1, 6) => 5,
        _ => unreachable!(),
    }
}

fn counts(w: usize) -> Vec<Count> {
    let rows: Vec<usize> = (0..1 << w)
        .filter(|&x| w == 2 || (x != 2 && x != 5))
        .collect();
    let mut edges = Vec::new();
    let mut v = [Count::default(); 64];
    let mut distribution = [0; 6];
    let matrix = [
        [1, 2, 0, 2, 1, 0],
        [0, 1, 1, 0, 1, 0],
        [0, 1, 0, 0, 1, 0],
        [0, 0, 0, 0, 1, 0],
        [1, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0],
    ];
    for &a in &rows {
        for &b in &rows {
            v[8 * a + b] = Count::small(1);
            let mut row = [0; 6];
            for &c in &rows {
                let vertical = (a ^ b) & (b ^ c);
                let diagonal = w == 3
                    && ((a ^ (b >> 1)) & ((b >> 1) ^ (c >> 2))
                        | ((a >> 2) ^ (b >> 1)) & ((b >> 1) ^ c))
                        & 1
                        != 0;
                if vertical == 0 && !diagonal {
                    edges.push((8 * a + b, 8 * b + c));
                    if w == 3 {
                        row[class(b, c)] += 1;
                    }
                }
            }
            if w == 3 {
                distribution[class(a, b)] += 1;
                assert_eq!(row, matrix[class(a, b)]);
            }
        }
    }
    if w == 3 {
        assert_eq!(distribution, [2, 8, 4, 4, 10, 8]);
    }
    let mut seq = vec![Count::default(), Count::small(rows.len() as u32)];
    for _ in 2..=N {
        let mut sum = Count::default();
        for x in v {
            sum.add(x);
        }
        seq.push(sum);
        let mut next = [Count::default(); 64];
        for &(s, t) in &edges {
            next[t].add(v[s]);
        }
        v = next;
    }
    assert_eq!(exhaustive(0, w), 1);
    for h in 1..=18 / w {
        assert_eq!(seq[h], Count::small(exhaustive(h, w)));
    }
    seq
}

// Coefficients of the denominator times the series, with offset 1.
fn product(seq: &[Count], denominator: &[i32], numerator: &[i32]) {
    for n in 0..=N {
        let (mut left, mut right) = (Count::default(), Count::default());
        let mut term = |s: Count, k: i32| {
            for _ in 0..k.abs() {
                if k > 0 {
                    left.add(s)
                } else {
                    right.add(s)
                }
            }
        };
        for (i, &c) in denominator.iter().enumerate().take(n + 1) {
            term(seq[n - i], c);
        }
        term(Count::small(1), -numerator.get(n).copied().unwrap_or(0));
        assert_eq!(left, right, "degree {n}");
    }
}

fn main() {
    let tails = wider();
    let args: Vec<_> = env::args().skip(1).collect();
    assert!(
        args.is_empty() || args.len() == 6,
        "expected zero or six table paths"
    );
    let a = counts(2);
    let b = counts(3);
    product(&a, &[1, -2, -2, 1], &[0, 4, 8, -4]);
    product(&b, &[1, -2, -1, -2, 1, 2], &[0, 6, 24, -20, -6, -20, 0, 16]);
    println!("Literal counts agree for heights 1..9 at width 2 and 1..6 at width 3.");
    println!("The empty arrays each have count 1. Both series have constant term 0.");
    println!("The two switch counts have the stated joint distribution through height 9.");
    println!("All 36 row pairs agree with the six classes and their transitions.");
    println!("Both series identities agree in degrees 0..210. Width 3 has defect 16 at 7.");
    assert_eq!(tails[0], b);
    for (index, (seq, path)) in std::iter::once(&a)
        .chain(tails.iter())
        .zip(&args)
        .enumerate()
    {
        let raw = fs::read_to_string(path).unwrap();
        let mut lines = raw
            .lines()
            .filter(|s| !s.trim().is_empty() && !s.starts_with('#'));
        for (h, c) in seq.iter().enumerate().skip(1) {
            let mut parts = lines.next().unwrap().split_whitespace();
            assert_eq!(parts.next().unwrap().parse::<usize>().unwrap(), h);
            assert_eq!(parts.next().unwrap(), c.decimal(), "height {h}");
            assert!(parts.next().is_none());
        }
        assert!(lines.next().is_none());
        println!("A{} agrees at all {N} heights.", 206981 + index);
    }
}

// q[j-1] is the coefficient of a(n-j), not its negative.
const MOD: i64 = 1009;
fn residue(a: Count) -> i64 {
    a.0.iter()
        .rev()
        .fold(0, |s, &d| (s * 1_000_000_000 + d as i64) % MOD)
}

// Compute the exact signed sum in base 10^9. The final answer must fit i64.
fn linear(terms: impl Iterator<Item = (Count, i64)>) -> i64 {
    let mut digits = [0i128; 20];
    for (a, c) in terms {
        for (s, d) in digits.iter_mut().zip(a.0) {
            *s += d as i128 * c as i128;
        }
    }
    for j in 0..19 {
        digits[j + 1] += digits[j].div_euclid(1_000_000_000);
        digits[j] = digits[j].rem_euclid(1_000_000_000);
    }
    digits
        .iter()
        .rev()
        .fold(0i128, |s, d| s * 1_000_000_000 + d)
        .try_into()
        .unwrap()
}

fn remainder(mut a: Vec<i64>, b: &[i64]) -> Vec<i64> {
    let lead = b.last().unwrap();
    let inv = (1..MOD).find(|x| x * lead % MOD == 1).unwrap();
    while a.len() >= b.len() {
        let t = a.last().unwrap() * inv % MOD;
        let pos = a.len() - b.len();
        for (i, c) in b.iter().enumerate() {
            a[pos + i] = (a[pos + i] - t * c).rem_euclid(MOD);
        }
        while a.last() == Some(&0) {
            a.pop();
        }
    }
    a
}

// r[n][i*m+j] counts arrays of height n beginning with rows i,j.
fn certificate(k: usize, h: usize, q: &[i64]) -> Vec<Count> {
    let mask = (1usize << (k - 1)) - 2;
    let alternating = |a: usize, b: usize, c: usize| (a ^ b) & (b ^ c);
    let rows: Vec<_> = (0..1usize << k)
        .filter(|&b| alternating(b << 1, b, b >> 1) & mask == 0)
        .collect();
    let m = rows.len();
    let mut edges = Vec::new();
    for (i, &u) in rows.iter().enumerate() {
        for (j, &v) in rows.iter().enumerate() {
            for (l, &w) in rows.iter().enumerate() {
                // Diagonal centres lie strictly inside the row.
                if alternating(u, v, w) == 0
                    && alternating(u << 1, v, w >> 1) & mask == 0
                    && alternating(u >> 1, v, w << 1) & mask == 0
                {
                    edges.push((i * m + j, j * m + l));
                }
            }
        }
    }
    let mut r = vec![vec![], vec![], vec![Count::small(1); m * m]];
    let mut a = vec![
        Count::default(),
        Count::small(m as u32),
        Count::small((m * m) as u32),
    ];
    for n in 3..=N {
        let mut next = vec![Count::default(); m * m];
        for &(i, j) in &edges {
            next[i].add(r[n - 1][j]);
        }
        let mut total = Count::default();
        for &x in &next {
            total.add(x);
        }
        a.push(total);
        r.push(next);
    }
    let mut den = vec![1];
    den.extend(q.iter().map(|c| -c));
    assert!(h >= q.len() + 2);
    let defect =
        |n: usize, i: usize| linear(den.iter().enumerate().map(|(j, &c)| (r[n - j][i], c)));
    let last: Vec<i64> = (0..m * m).map(|i| defect(h, i)).collect();
    assert!((0..m * m).all(|i| defect(h + 1, i) == 0));
    let sum: i64 = last.iter().sum();
    assert_ne!(sum, 0);
    let support = last.iter().filter(|&&x| x != 0).count();
    // All terms of the numerator above degree h vanish by the vector equality.
    let mut u: Vec<_> = (0..=h)
        .map(|n| {
            den.iter()
                .take(n + 1)
                .enumerate()
                .map(|(j, c)| residue(a[n - j]) * (c % MOD))
                .sum::<i64>()
                .rem_euclid(MOD)
        })
        .collect();
    let mut v: Vec<_> = den.iter().map(|c| c.rem_euclid(MOD)).collect();
    assert_eq!(u[h], sum.rem_euclid(MOD));
    assert!(u[h] != 0 && v[q.len()] != 0);
    while !v.is_empty() {
        let w = remainder(u, &v);
        u = v;
        v = w;
    }
    println!("Width {k}, rows {m}, edges {}, order {}, last index {h}, support {support}, sum {sum}, gcd residue {u:?}",edges.len(),q.len());
    assert_eq!(u.len(), 1);
    for n in h + 1..=N {
        assert_eq!(
            linear(den.iter().enumerate().map(|(j, &c)| (a[n - j], c))),
            0
        );
    }
    a
}

fn wider() -> Vec<Vec<Count>> {
    let mut totals = Vec::new();
    assert!((2..=31).all(|i| MOD % i != 0));
    let mut next = 3;
    for line in include_str!("coefficients.txt").lines() {
        let v: Vec<i64> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        assert_eq!(v[0], next);
        totals.push(certificate(next as usize, v[1] as usize, &v[2..]));
        next += 1;
    }
    assert_eq!(next, 8);
    totals
}
