//! Suffix array construction.
//!
//! Builds a suffix array using a simple O(n log²n) algorithm.

/// Build a suffix array for the given byte sequence.
///
/// Returns indices sorted by the lexicographic order of their suffixes.
pub fn build_suffix_array(data: &[u8]) -> Vec<usize> {
    let n = data.len();
    if n == 0 {
        return vec![];
    }

    let mut sa: Vec<usize> = (0..n).collect();
    let mut rank: Vec<i32> = data.iter().map(|&b| b as i32).collect();
    let mut tmp = vec![0i32; n];

    let mut k = 1usize;
    while k < n {
        let kk = k;
        sa.sort_by(|&a, &b| {
            let ra = rank[a];
            let rb = rank[b];
            match ra.cmp(&rb) {
                std::cmp::Ordering::Equal => {
                    let ra2 = if a + kk < n { rank[a + kk] } else { -1 };
                    let rb2 = if b + kk < n { rank[b + kk] } else { -1 };
                    ra2.cmp(&rb2)
                }
                other => other,
            }
        });

        tmp[sa[0]] = 0;
        for i in 1..n {
            tmp[sa[i]] = tmp[sa[i - 1]];
            let prev = sa[i - 1];
            let curr = sa[i];
            if rank[prev] != rank[curr] || {
                let rp = if prev + kk < n { rank[prev + kk] } else { -1 };
                let rc = if curr + kk < n { rank[curr + kk] } else { -1 };
                rp != rc
            } {
                tmp[sa[i]] += 1;
            }
        }

        std::mem::swap(&mut rank, &mut tmp);
        if rank[sa[n - 1]] == n as i32 - 1 {
            break;
        }
        k *= 2;
    }

    sa
}

/// Starting points of the rotations of `data`, in sorted order.
pub(crate) fn sort_rotations(data: &[u8]) -> Vec<usize> {
    let n = data.len();
    let mut order: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = data.iter().map(|&b| b as usize).collect();
    let mut next = vec![0; n];

    // After each pass, `rank` orders rotations by their first `2 * k` bytes.
    let mut k = 1;
    while k < n {
        let key = |i: usize| (rank[i], rank[(i + k) % n]);
        order.sort_unstable_by_key(|&i| key(i));
        next[order[0]] = 0;
        for w in order.windows(2) {
            next[w[1]] = next[w[0]] + usize::from(key(w[0]) != key(w[1]));
        }
        std::mem::swap(&mut rank, &mut next);
        if rank[order[n - 1]] == n - 1 {
            return order;
        }
        k *= 2;
    }
    // Only one byte, or the input repeats a shorter block: the rotations that
    // tie are identical.
    order.sort_by_key(|&i| rank[i]);
    order
}
