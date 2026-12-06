pub fn cut_positions(seq: &[u8]) -> Vec<usize> {
    let mut position = 0;
    let mut restriction_sites = Vec::new();

    for 
    todo!()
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
}