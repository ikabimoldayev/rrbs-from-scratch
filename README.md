# RRBS pipeline in Rust (learning project)

A from-scratch implementation of the processing steps for RRBS (reduced representation bisulfite sequencing) data, written in Rust.

**This is a practice project.** The aim is to understand how RRBS processing, alignment and methylation calling work by writing every part by hand, and to improve my Rust along the way. It is not meant to replace established tools such as Trim Galore or Bismark, and it makes no claim of being novel or production-ready.

## Status

| Step | In | Out | Status |
|---|---|---|---|
| A. Digest the reference | reference FASTA | BED of expected MspI fragments | done |
| B. Trim reads | raw FASTQ | clean FASTQ | planned |
| C. Index fragments | fragment list | searchable index | planned |
| D. Align (bisulfite-aware) | clean FASTQ + index | position and strand per read | planned |
| E. Call methylation | alignments, reads, reference | methylated or not at each CpG | planned |
| F. Summarise and QC | calls | per-CpG counts, conversion rate, M-bias | planned |

Only step A exists so far.

## Background

In RRBS the genome is cut with the enzyme MspI, which recognises `CCGG` and cuts after the first `C` (`C^CGG`). Short fragments (roughly 40 to 220 bp) are kept, then treated with bisulfite, which turns unmethylated C into T while methylated C stays C. Reads therefore start at MspI cut sites, and the pipeline has to undo the bisulfite conversion to recover methylation.

## Step A: digest the reference

Finds every MspI fragment in a reference genome and writes the ones in a chosen size range as BED.

**Input:** a FASTA file, a minimum length and a maximum length.
**Output:** a tab-separated BED file with four columns: chromosome, start, end, length. Coordinates are 0-based, and `end` is excluded.

What it does for each sequence:

1. Finds every `CCGG` (case-insensitive, so soft-masked genomes work) and records the cut position, one base after the start of the match.
2. Turns the cut positions into fragments.
3. Drops the first and the last fragment of each sequence, because only one of their ends is a real MspI cut.
4. Keeps fragments whose length is within the given range.

Notes:

- Two `CCGG` sites can never overlap, so no site is counted twice.
- Windows containing `N` never match.
- The whole FASTA file is read into memory (about 3 GB for a mouse genome). Streaming is a possible later improvement.

### Usage

```bash
cargo run --release -- <genome.fa> <out.bed> <min_len> <max_len>
```

Example with the small test file, which should produce a single line, `chr_toy 4 12 8` (tab-separated):

```bash
mkdir -p results
cargo run --release -- testdata/toy.fa results/fragments.bed 1 100
cat results/fragments.bed
```

### Tests

```bash
cargo test
```

The unit tests cover the cut positions, fragment construction, the size filter and the FASTA parser.

### Checking against a second method

`python_check.py` re-derives the fragments for one chromosome with a short independent Python script and compares them with the BED file. It also checks that every fragment starts with `CGG` and ends with `C`. The genome path and the chromosome name are written inside the script (it currently points at `../data/fasta/GRCm38.p6.genome.fa` and checks `chr19`), and it expects the BED at `results/fragments.bed`. Edit them to match your setup.

### Result on mouse mm10 (GRCm38.p6), size range 40 to 220

| Measure | Value |
|---|---|
| Run time (release build, laptop) | about 9.5 s |
| Fragments | 345,302 |
| Bases covered | 39,246,226 (about 1.4% of the genome) |
| Check on chr19 | identical to the independent Python result (9,153 fragments) |

## Repository layout

```
.
├── README.md
├── Cargo.toml
├── Cargo.lock
├── python_check.py
├── src/
│   ├── lib.rs        # module declarations
│   ├── main.rs       # command line: reads FASTA, digests, writes BED
│   ├── fasta.rs      # FASTA parser
│   └── digest.rs     # cut positions, fragments, size filter
└── testdata/
    └── toy.fa
```

Genome files, FASTQ data and generated results are not part of the repository.

## Requirements

- Rust (stable), installed with [rustup](https://rustup.rs)
- Python 3, only for `python_check.py`

## Planned next

1. Read a FASTQ file and check the read starts (`CGG` or `TGG` in a directional library).
2. Trimming, including the adapter and the extra bases added at the 3' end by end repair.
3. A bisulfite-aware aligner, built in stages: exact matches, C-to-T conversion on both strands, mismatches, handling of ambiguous reads, indels, seed-and-extend.
4. Methylation calling and per-CpG summaries.

## License

No license has been chosen yet, so all rights are reserved by default. Add a `LICENSE` file if you want others to be able to reuse the code.
