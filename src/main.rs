use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use step_a_digest::{digest, fasta};

fn main() -> Result<(), Box<dyn Error>> {
    // 1. arguments
    let args: Vec<String> = env::args().collect();
    if args.len() != 5 {
        eprintln!("Usage: {} <genome.fa> <out.bed> <min_len> <max_len>", args[0]);
        std::process::exit(1);
    }
    let fasta_path = Path::new(&args[1]);
    let min: usize = args[3].parse()?;
    let max: usize = args[4].parse()?;

    // 2. read the genome
    let records = fasta::read_fasta(fasta_path)?;

    // 3. open the output file
    let out_file = File::create(&args[2])?;
    let mut out = BufWriter::new(out_file);

    // 4. digest each chromosome and write its fragments
    for record in &records {
        let fragments = digest::digest(&record.seq);
        let kept = digest::filter_fragments(fragments, min, max);
        for f in kept {
            writeln!(out, "{}\t{}\t{}\t{}", record.name, f.start, f.end, f.end - f.start)?;
        }
    }

    out.flush()?;
    Ok(())
}