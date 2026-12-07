# Discrete Mathematics and Its Applications: study companion

Original college-level notes for Kenneth H. Rosen's *Discrete Mathematics and Its Applications*, eighth edition (McGraw-Hill Education, copyright 2019, ISBN 9781259676512). The notes follow the order of all 13 chapters, 72 numbered sections, and three appendices in the print edition. The section wording, explanations and answered practice questions are original.

## Read and search

From this repository, run `python3 -m http.server 8000` and open [the local reader](http://localhost:8000). It uses pinned CDN assets to render and highlight the notes. You can read the Markdown files directly on GitHub too. No public Pages deployment is assumed.

## Python and Rust: a certificate for bipartiteness

```sh
python3 examples/python/bipartite.py
cargo test --manifest-path examples/rust/Cargo.toml -- --nocapture
cargo run --manifest-path examples/rust/Cargo.toml
```

The breadth-first lab in [graphs](chapters/10.md) returns either a valid two-coloring of every component or an odd cycle witnessing failure. Vertices are labeled from 0 through n−1 and edges are undirected. Starting each component covers isolated vertices. A same-color edge and the parent-tree paths to the first shared ancestor make an odd cycle: the tree path has even length, and the extra edge adds one. If every edge connects different colors there is no contradiction and the coloring certifies success.

Each language checks all 33,868 simple labeled graphs with up to six vertices against brute-force color assignment and validates the returned certificate itself. The lab separately checks a self-loop, excluded from the enumeration of simple graphs. The bounded exhaustive suite is not a proof for larger graphs.

## Sources

- [Publisher title and formats](https://www.mheducation.com/highered/product/discrete-mathematics-and-its-applications-rosen.html?isbn=9781259676512)
- [Eighth-edition catalog record](https://lccn.loc.gov/2018008740)
- [Publisher's eighth-edition contents, university-hosted copy](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=4)

This unofficial companion does not reproduce the textbook's prose, figures, or problem sets. The license applies only to original companion materials.

## Chapter index

- [01 · Foundations: Logic and Proofs](chapters/01.md)
- [02 · Basic Structures: Sets, Functions, Sequences, Sums, and Matrices](chapters/02.md)
- [03 · Algorithms](chapters/03.md)
- [04 · Number Theory and Cryptography](chapters/04.md)
- [05 · Induction and Recursion](chapters/05.md)
- [06 · Counting](chapters/06.md)
- [07 · Discrete Probability](chapters/07.md)
- [08 · Advanced Counting Techniques](chapters/08.md)
- [09 · Relations](chapters/09.md)
- [10 · Graphs](chapters/10.md)
- [11 · Trees](chapters/11.md)
- [12 · Boolean Algebra](chapters/12.md)
- [13 · Modeling Computation](chapters/13.md)
- [Appendix 1 · Axioms for real numbers and positive integers](chapters/appendix-1.md)
- [Appendix 2 · Exponential and logarithmic functions](chapters/appendix-2.md)
- [Appendix 3 · Pseudocode](chapters/appendix-3.md)
