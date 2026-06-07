//! Suffix array construction.

pub fn build_suffix_array(data: &[u8]) -> Vec<usize> {
    if data.is_empty() {
        return Vec::new();
    }

    let n = data.len();
    let mut sa: Vec<usize> = (0..n).collect();

    // Sort suffixes lexicographically
    sa.sort_by(|&a, &b| {
        let sa = &data[a..];
        let sb = &data[b..];
        sa.cmp(sb)
    });

    sa
}

/// Build a suffix array using a sentinel-augmented approach.
/// Appends a sentinel byte (0) that is smaller than all other bytes.
pub fn build_with_sentinel(data: &[u8]) -> Vec<usize> {
    let mut augmented = data.to_vec();
    augmented.push(0); // Sentinel
    let sa = build_suffix_array(&augmented);
    // Filter out the sentinel suffix (index n)
    sa.into_iter().filter(|&i| i < data.len()).collect()
}

/// Compute the LCP (Longest Common Prefix) array from data and its suffix array.
pub fn build_lcp_array(data: &[u8], sa: &[usize]) -> Vec<usize> {
    if data.is_empty() || sa.is_empty() {
        return Vec::new();
    }

    let n = data.len();
    let mut rank = vec![0usize; n];
    for (i, &suf) in sa.iter().enumerate() {
        rank[suf] = i;
    }

    let mut lcp = vec![0usize; n];
    let mut h: usize = 0;

    for i in 0..n {
        if rank[i] > 0 {
            let j = sa[rank[i] - 1];
            while i + h < n && j + h < n && data[i + h] == data[j + h] {
                h += 1;
            }
            lcp[rank[i]] = h;
            h = h.saturating_sub(1);
        }
    }

    lcp
}

/// Find all occurrences of a pattern in the data using the suffix array.
pub fn search(data: &[u8], sa: &[usize], pattern: &[u8]) -> Vec<usize> {
    if pattern.is_empty() || data.is_empty() || sa.is_empty() {
        return Vec::new();
    }

    let n = sa.len();
    let mut lo = 0;
    let mut hi = n;

    // Find lower bound
    while lo < hi {
        let mid = (lo + hi) / 2;
        let suffix = &data[sa[mid]..];
        if suffix.starts_with(pattern) || suffix.cmp(pattern) == std::cmp::Ordering::Less {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }

    let upper = lo;
    lo = 0;
    hi = n;

    // Find actual lower bound
    while lo < hi {
        let mid = (lo + hi) / 2;
        if &data[sa[mid]..] < pattern {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    let lower = lo;

    let mut results: Vec<usize> = (lower..upper)
        .filter_map(|i| {
            if data.get(sa[i]..).is_some_and(|s| s.starts_with(pattern)) {
                Some(sa[i])
            } else {
                None
            }
        })
        .collect();
    results.sort();
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert!(build_suffix_array(&[]).is_empty());
    }

    #[test]
    fn test_single_byte() {
        let sa = build_suffix_array(b"a");
        assert_eq!(sa, vec![0]);
    }

    #[test]
    fn test_banana() {
        let data = b"banana";
        let sa = build_suffix_array(data);
        // Suffixes sorted: a, ana, anana, banana, na, nana
        assert_eq!(sa, vec![5, 3, 1, 0, 4, 2]);
    }

    #[test]
    fn test_lcp_array() {
        let data = b"banana";
        let sa = build_suffix_array(data);
        let lcp = build_lcp_array(data, &sa);
        assert_eq!(lcp.len(), data.len());
        // LCP[0] should be 0
        assert_eq!(lcp[0], 0);
    }

    #[test]
    fn test_search() {
        let data = b"banana";
        let sa = build_suffix_array(data);
        let results = search(data, &sa, b"ana");
        assert!(results.contains(&1));
        assert!(results.contains(&3));
    }

    #[test]
    fn test_sorted_correctly() {
        let data = b"mississippi";
        let sa = build_suffix_array(data);
        for i in 1..sa.len() {
            assert!(&data[sa[i]..] >= &data[sa[i - 1]..]);
        }
    }
}
