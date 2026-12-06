import re

parts, keep = [], False
with open("../data/fasta/GRCm38.p6.genome.fa") as f:
    for line in f:
        if line.startswith(">"):
            if keep:
                break                      # chr19 is finished
            keep = line[1:].split()[0] == "chr19"
        elif keep:
            parts.append(line.strip().upper())
seq = "".join(parts)
print("chr19 length:", len(seq))

cuts = [m.start() + 1 for m in re.finditer("CCGG", seq)]
bounds = [0] + cuts + [len(seq)]
pairs = list(zip(bounds, bounds[1:]))[1:-1]            # drop first and last
expected = {(a, b) for a, b in pairs if 40 <= b - a <= 220}

actual = set()
with open("results/fragments.bed") as f:
    for line in f:
        name, a, b, _ = line.split("\t")
        if name == "chr19":
            actual.add((int(a), int(b)))

print(expected == actual, len(expected), len(actual))
print(all(seq[a:a+3] == "CGG" and seq[b-1] == "C" for a, b in expected))