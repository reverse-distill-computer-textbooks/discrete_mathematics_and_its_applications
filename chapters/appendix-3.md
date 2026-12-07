# Appendix 3 · Pseudocode

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

## Specify input, output and invariant

Pseudocode lets a reader inspect an algorithm without needing to check a language's syntax rules. It still needs precise assignment, indexing, scope and stopping conditions. State whether a loop bound is inclusive and whether a routine modifies its inputs. For an empty sequence, say whether the routine returns a defined result or has a nonempty-input assumption.

Here is an original routine using zero-based indexing. It returns the first matching index, or NONE. It does not change the sequence.

~~~text
first_index(items, target):
    for i from 0 while i < length(items):
        if items[i] equals target:
            return i
    return NONE
~~~

Before each iteration, no earlier index contains the target. This invariant proves that a returned match is the first; exhaustion proves NONE is correct. The index increases each iteration and is bounded by the sequence length, so the routine halts for a finite input. If indexing and equality each have constant cost, the worst case makes n equality checks and uses constant auxiliary storage. If equality itself scans long records, charge separately for that work. An actual language implementation also needs to specify representation of equality and NONE.

## Preserve semantics when implementing

Trace a minimal example by hand before coding. For items [4,7,4] and target 4, return 0, not 2. Test the cases that encode a boundary: empty input, no match, duplicate matches, and match at the final position. Count a mutation of conditions separately from refactoring names. Changing return to assignment inside the loop could silently change the implementation into a last-match finder.

**Why / when:** Use pseudocode to reason independently of framework details. Add explicit preconditions, postconditions and progress arguments when correctness or complexity relies on them.

## Original drill

A language starts arrays at 1, but the pseudocode is copied with the same bounds. What must change before testing? **Answer:** Visit indices 1 through length(items), and decide whether the public contract returns one-based positions or converts to zero-based indices.
