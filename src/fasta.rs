use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

#[derive(Debug, PartialEq)]
pub struct Record {
    pub name: String,
    pub seq: Vec<u8>,
}

pub fn read_fasta(path: &Path) -> io::Result<Vec<Record>> {
    let mut records = Vec::new();
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;

        if line.starts_with('>') {
            let name = line[1..].split_whitespace().next().unwrap_or("").to_string();
            records.push(Record { name, seq: Vec::new() });
        } else if let Some(record) = records.last_mut() {
            record.seq.extend_from_slice(line.trim().as_bytes());
        }
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_toy_file() {
        let records = read_fasta(Path::new("testdata/toy.fa")).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].name, "chr_toy");
        assert_eq!(records[0].seq, b"AAACCGGTTTTCCGGAA".to_vec());
        assert_eq!(records[1].name, "chr_none");
        assert_eq!(records[1].seq, b"acgtacgt".to_vec());
    }
}