#[derive(Debug, PartialEq)]
pub struct Fragment {
    pub start: usize,
    pub end: usize,
}

pub fn cut_positions(seq: &[u8]) -> Vec<usize> {
    let mut restriction_sites = Vec::new();
    for (i, window) in seq.windows(4).enumerate() {
        if window.eq_ignore_ascii_case(b"CCGG") {
            restriction_sites.push(i + 1);
        }
    }
    restriction_sites
}

pub fn digest(seq: &[u8]) -> Vec<Fragment> {
    let restriction_sites = cut_positions(seq);

    let mut boundaries = vec![0];
    boundaries.extend(restriction_sites);
    boundaries.push(seq.len());

    let mut fragments = Vec::new();
    for window in boundaries.windows(2) {
        fragments.push(Fragment { start: window[0], end: window[1] });
    }
    fragments
}

pub fn filter_fragments(fragments: Vec<Fragment>, min: usize, max: usize) -> Vec<Fragment> {
    let n = fragments.len();
    let mut kept = Vec::new();

    for (i, f) in fragments.into_iter().enumerate() {
        // first and last fragment are chromosome ends, not real MspI fragments
        if i == 0 || i + 1 == n {
            continue;
        }
        let length = f.end - f.start;
        if length < min || length > max {
            continue;
        }
        kept.push(f);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sites() {
        assert_eq!(cut_positions(b"AAACCGGTTTTCCGGAA"), vec![4, 12]);
    }

    #[test]
    fn adjacent_and_lowercase() {
        assert_eq!(cut_positions(b"ccggCCGG"), vec![1, 5]);
    }

    #[test]
    fn no_site() {
        assert!(cut_positions(b"ACG").is_empty());
    }

    #[test]
    fn three_fragments() {
        assert_eq!(
            digest(b"AAACCGGTTTTCCGGAA"),
            vec![
                Fragment { start: 0, end: 4 },
                Fragment { start: 4, end: 12 },
                Fragment { start: 12, end: 17 },
            ]
        );
    }

    #[test]
    fn keeps_only_middle_fragment() {
        let kept = filter_fragments(digest(b"AAACCGGTTTTCCGGAA"), 1, 100);
        assert_eq!(kept, vec![Fragment { start: 4, end: 12 }]);
    }

    #[test]
    fn too_short_is_removed() {
        // the middle fragment has length 8, so min 9 removes it
        let kept = filter_fragments(digest(b"AAACCGGTTTTCCGGAA"), 9, 100);
        assert!(kept.is_empty());
    }

    #[test]
    fn single_fragment_gives_nothing() {
        let kept = filter_fragments(digest(b"ACGTACGT"), 1, 100);
        assert!(kept.is_empty());
    }

    #[test]
    fn empty_list_gives_nothing() {
        assert!(filter_fragments(Vec::new(), 1, 100).is_empty());
    }

    #[test]
    fn size_range_picks_one_of_two() {
        // fragments: (0,4) (4,12) (12,19) (19,24); the middle two have lengths 8 and 7
        let seq = b"AAACCGGTTTTCCGGAAACCGGTT";
        let only_long = filter_fragments(digest(seq), 8, 100);
        assert_eq!(only_long, vec![Fragment { start: 4, end: 12 }]);
        let only_short = filter_fragments(digest(seq), 1, 7);
        assert_eq!(only_short, vec![Fragment { start: 12, end: 19 }]);
    }
}