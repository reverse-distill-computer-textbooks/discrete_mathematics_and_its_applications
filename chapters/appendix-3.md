# Appendix 3 · Pseudocode

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

## Learning goals

- Read and write algorithms in the textbook-style pseudocode used throughout the book (procedure headers, := assignment, braces for comments, if/then/else, for and while loops, nested loops, calls to other procedures, return).
- Translate that pseudocode faithfully into a real language (Python here), handling 1-based lists, inclusive loop bounds and simultaneous swaps correctly.
- Trace a pseudocode procedure by hand on a small input and state what it returns.
- State a procedure's input, output, precondition, loop invariant and termination argument, as needed for the correctness proofs of [Chapter 5](05.md) and the complexity counts of [Chapter 3](03.md).

## Conventions at a glance

The book's pseudocode is a structured, language-neutral notation: precise enough to analyse, free of a real language's syntax details. The table summarises the constructs and a faithful Python rendering. Lists in the book's style are written a1, a2, ..., an and indexed from 1; Python lists are indexed from 0, so position i is `a[i - 1]` in Python.

| Construct | Pseudocode | Python |
|---|---|---|
| procedure header | `procedure name(x: integer, L: list)` | `def name(x, L):` |
| assignment | `x := expression` | `x = expression` |
| interchange | `interchange a and b` | `a, b = b, a` |
| comment | `{this is a comment}` | `# this is a comment` |
| block | `begin ... end` or indentation | indentation |
| one-way choice | `if c then S` | `if c:` |
| two-way choice | `if c then S1 else S2` | `if c: ... else: ...` |
| multi-way choice | `if c1 then S1 else if c2 then S2 else S3` | `if ... elif ... else` |
| counted loop | `for i := 1 to n` | `for i in range(1, n + 1):` |
| conditional loop | `while c` | `while c:` |
| result | `return x` | `return x` |
| list element | `ai` | `a[i - 1]` |

Ordinary mathematical notation is allowed inside expressions: ⌊x⌋, ⌈x⌉, n mod d, a | b, √x, max, sets, and so on. The point of pseudocode is that the operations are unambiguous, not that every one is a single machine instruction.

## Procedure statements, assignments and comments

**Procedure statement.** An algorithm begins with a header naming it and listing its inputs with their types, for example `procedure largest(a1, a2, ..., an: integers)`. The types state the precondition (what the procedure may assume about its inputs). Anything not listed is not an input.

**Assignment.** `variable := expression` evaluates the right-hand side using the current values, then stores the result in the variable. The symbol := is used to separate this from the equality test =, which only compares. So `x := x + 1` is a meaningful update while x = x + 1 is a (false) condition. The right side may be any well-defined expression, including a call to another procedure: `g := gcd(a, b)`.

**Interchange.** `interchange a and b` swaps the two values simultaneously. A real language without simultaneous assignment needs a temporary:

```text
t := a
a := b
b := t
```

Writing `a := b` then `b := a` loses the original value of a (both end up equal to the old b).

**Comments.** Text in curly braces, such as `{x is now the largest element seen so far}`, is ignored by the execution; it explains the algorithm. A good comment states an invariant or a fact that holds at that point rather than restating the statement.

## Blocks and conditionals

**Blocks.** Several statements grouped together are executed in order, top to bottom, and act as a single statement. The book's style groups them by `begin ... end` or simply by indentation; these notes use indentation, as Python does.

**Conditionals.**

```text
if condition then
    statement block                {executed only when condition is true}

if condition then
    block 1                        {condition true}
else
    block 2                        {condition false}

if condition 1 then
    block 1
else if condition 2 then
    block 2
...
else
    block n                        {only the first true condition's block runs}
```

The conditions of an else-if chain are tested in order and only the first true one acts; so `if x > 0 ... else if x > 10 ...` never reaches the second block for x = 12. Order conditions from most specific to least specific.

## Loops

**For loops.** `for variable := initial value to final value` executes the body once for each integer from the initial value to the final value **inclusive**, increasing the loop variable by 1 after each pass. Conventions to remember:

- If the initial value is larger than the final value, the body is not executed at all.
- The body should not assign to the loop variable or to the bounds; the number of passes is fixed when the loop starts.
- After the loop, do not rely on the loop variable's value unless the procedure says what it is.
- A variant `for all elements with a certain property` (for example `for each x in S`) runs the body once per element, in an order the procedure must specify if the order matters.

**While loops.** `while condition` tests the condition; if it is true, the body runs and the test repeats; when the test is false, execution continues after the loop. The body must change something the condition depends on, or the loop never ends.

A for loop can always be rewritten as a while loop:

```text
for i := 1 to n            ≡      i := 1
    S                             while i ≤ n
                                      S
                                      i := i + 1
```

(The while form makes explicit that the loop does nothing when n < 1 and that i ends at n + 1 when n ≥ 0; the for form leaves the final value unspecified.)

**Loops within loops.** In a nested loop the inner loop runs to completion for each pass of the outer loop. Counting passes is the basis of the operation counts in Chapter 3: `for i := 1 to n` with inner `for j := i + 1 to n` executes the inner body n(n−1)/2 times, once for each pair i < j.

## Procedures calling procedures, and return

A procedure may call another procedure (or itself, which is recursion, Section 5.4) by name with suitable arguments, for example `m := largest(b1, ..., bk)`. The call runs the called procedure on those arguments and its returned value is used in the expression.

`return x` ends the procedure at once and makes x its output. Statements after a `return` in the same branch are not executed, and a `return` inside a loop also ends the loop. A procedure may instead (or also) produce its result by changing its inputs, such as a sort that rearranges a1, ..., an; a closing comment like `{a1, ..., an is now in increasing order}` should then say so.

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

The same routine in the book's 1-based style, with the invariant as a comment:

~~~text
procedure first_index(x: integer, a1, a2, ..., an: integers)
for i := 1 to n
    {x is not among a1, ..., a(i−1)}
    if ai = x then return i
return 0                           {0 means x is not in the list}
~~~

Here 0 plays the role of NONE because 0 is never a valid 1-based position.

## Preserve semantics when implementing

Trace a minimal example by hand before coding. For items [4,7,4] and target 4, return 0, not 2. Test the cases that encode a boundary: empty input, no match, duplicate matches, and match at the final position. Count a mutation of conditions separately from refactoring names. Changing return to assignment inside the loop could silently change the implementation into a last-match finder.

**Why / when:** Use pseudocode to reason independently of framework details. Add explicit preconditions, postconditions and progress arguments when correctness or complexity relies on them.

A translation checklist:

1. Map each 1-based index i to `i - 1` (or shift the whole loop and adjust every use consistently, never only some uses).
2. Make `to` bounds inclusive: `for i := a to b` becomes `range(a, b + 1)`.
3. Keep simultaneous updates simultaneous (interchange, or two assignments whose right-hand sides use old values).
4. Keep `return` where it is: moving it out of a loop changes which element is reported.
5. Keep integer operations integral: ⌊n/2⌋ is `n // 2`, n mod d is `n % d` (for d > 0 Python's % already gives 0 ≤ r < d).

## Translated examples

Each example gives original pseudocode, its Python translation and a hand trace.

**Example 1 (if / else-if inside a for loop): the spread max − min of a nonempty list.**

~~~text
procedure spread(a1, a2, ..., an: integers, n ≥ 1)
largest := a1
smallest := a1
for i := 2 to n
    if ai > largest then largest := ai
    else if ai < smallest then smallest := ai
    {largest and smallest are the max and min of a1, ..., ai}
return largest − smallest
~~~

The else-if is safe because an element cannot be both larger than the current maximum and smaller than the current minimum (smallest ≤ largest always). Trace on 7, 2, 9, 4, 11, 3: (largest, smallest) goes (7, 7) → (7, 2) → (9, 2) → (9, 2) → (11, 2) → (11, 2); return 11 − 2 = 9. The loop body runs n − 1 times with at most 2 comparisons each, so at most 2(n − 1) comparisons.

**Example 2 (nested loops): count pairs i < j with ai + aj = t.**

~~~text
procedure count_pairs(a1, ..., an: integers, t: integer)
count := 0
for i := 1 to n − 1
    for j := i + 1 to n
        if ai + aj = t then count := count + 1
return count
~~~

The inner test runs n(n−1)/2 times, so this is Θ(n²). On 4, 1, 6, 3, 5, 2 with t = 7 the qualifying pairs of values are (4, 3), (1, 6), (5, 2), so it returns 3.

**Example 3 (a while loop, and a procedure that calls another).**

~~~text
procedure gcd(a, b: positive integers)
while b ≠ 0
    r := a mod b
    a := b
    b := r
    {gcd(a, b) is unchanged}
return a

procedure lcm(a, b: positive integers)
return a · b / gcd(a, b)
~~~

Trace gcd(252, 198): (a, b) = (252, 198) → (198, 54) → (54, 36) → (36, 18) → (18, 0); return 18. Then lcm(252, 198) = 49896/18 = 2772. Termination: b is a nonnegative integer that strictly decreases (the new b is a remainder mod the old b).

**Example 4 (interchange and two moving indices): reverse a list in place.**

~~~text
procedure reverse(a1, ..., an)
i := 1
j := n
while i < j
    interchange ai and aj
    i := i + 1
    j := j − 1
{a1, ..., an is now in reverse order}
~~~

On 5, 8, 1, 9, 2: swap positions 1 and 5 → 2, 8, 1, 9, 5; swap 2 and 4 → 2, 9, 1, 8, 5; now i = j = 3, stop. The list is reversed and the procedure returns nothing; its effect is on its input.

The Python translations, runnable with `python3 -I`:

```python
def spread(a):
    largest = smallest = a[0]
    for i in range(2, len(a) + 1):
        if a[i - 1] > largest:
            largest = a[i - 1]
        elif a[i - 1] < smallest:
            smallest = a[i - 1]
    return largest - smallest

def count_pairs(a, t):
    count = 0
    n = len(a)
    for i in range(1, n):
        for j in range(i + 1, n + 1):
            if a[i - 1] + a[j - 1] == t:
                count += 1
    return count

def gcd(a, b):
    while b != 0:
        r = a % b
        a = b
        b = r
    return a

def lcm(a, b):
    return a * b // gcd(a, b)

def reverse_in_place(a):
    i, j = 1, len(a)
    while i < j:
        a[i - 1], a[j - 1] = a[j - 1], a[i - 1]
        i += 1
        j -= 1

print(spread([7, 2, 9, 4, 11, 3]))
print(count_pairs([4, 1, 6, 3, 5, 2], 7))
print(gcd(252, 198), lcm(252, 198))
xs = [5, 8, 1, 9, 2]
reverse_in_place(xs)
print(xs)
```

Expected output:

```text
9
3
18 2772
[2, 9, 1, 8, 5]
```

## Original drill

A language starts arrays at 1, but the pseudocode is copied with the same bounds. What must change before testing? **Answer:** Visit indices 1 through length(items), and decide whether the public contract returns one-based positions or converts to zero-based indices.

## Common mistakes / exam traps

- **Exclusive bounds.** `for i := 1 to n` includes n; `range(1, n)` silently drops the last pass.
- **Mixing index bases.** Converting some uses of ai to `a[i]` and others to `a[i - 1]`.
- **Sequential instead of simultaneous swap.** `a := b; b := a` copies rather than swaps.
- **Confusing := and =.** One stores, the other tests. In a trace, an `if x = y` never changes x.
- **Changing the loop variable inside a for loop.** Not allowed in this style; use a while loop if the step varies.
- **Relying on the loop variable after a for loop.** Its final value is not specified.
- **Forgetting that return ends the procedure** (and every loop it is inside). A trace must stop there.
- **Else-if versus separate ifs.** Two separate `if`s can both act; an else-if chain acts at most once.
- **No progress in a while loop.** Check that the condition's variables change toward making it false; give a decreasing nonnegative integer when asked to prove termination.
- **Unstated assumptions.** If the procedure reads a1, the input must be nonempty; say so in the header.

## Cheat sheet

```text
procedure name(inputs: types)        header; types = precondition
x := e                               evaluate e, then store in x
interchange a and b                  simultaneous swap (t := a; a := b; b := t)
{ ... }                              comment / assertion
if c then S [else S']                else-if chains: first true branch only
for i := a to b                      inclusive, step +1, zero passes if a > b; don't modify i
while c                              test before each pass; body must make progress
return x                             leave procedure (and all loops) with output x
ai (1-based)                         Python a[i - 1];  ⌊n/2⌋ → n // 2;  n mod d → n % d
nested for i := 1 to n, j := i+1 to n    inner body runs n(n−1)/2 times
```

## Practice problems with solutions

**1.** Translate into Python and give the result for the list 4, 9, 2, 6:

~~~text
procedure tail_sum(a1, ..., an: integers)
s := 0
for i := 2 to n
    s := s + ai
return s
~~~

**Solution.** `s = 0`, then `for i in range(2, n + 1): s += a[i - 1]`, then `return s`. The loop adds a2 + a3 + a4 = 9 + 2 + 6 = 17. Two classic slips: `range(2, n)` would drop a4 (giving 11), and `a[i]` instead of `a[i - 1]` would add 2 + 6 and then fail with an index error.

**2.** Trace this procedure on a1, a2, a3 = 3, 1, 2 and give its output. In general, how many times does the inner statement run?

~~~text
procedure tri(a1, ..., an: integers)
s := 0
for i := 1 to n
    for j := 1 to i
        s := s + ai · aj
return s
~~~

**Solution.** i = 1: j = 1 adds 9 (s = 9). i = 2: j = 1 adds 1·3 = 3, j = 2 adds 1 (s = 13). i = 3: j = 1 adds 6, j = 2 adds 2, j = 3 adds 4 (s = 25). Output 25. The inner statement runs 1 + 2 + ... + n = n(n+1)/2 times (6 for n = 3).

**3.** Write pseudocode that, in one pass over a nonempty list, returns the maximum and the number of times it occurs. Give the invariant and run it on 3, 7, 2, 7, 5, 7, 1.

**Solution.**

~~~text
procedure max_count(a1, ..., an: integers, n ≥ 1)
m := a1
c := 1
for i := 2 to n
    {m = max(a1, ..., a(i−1)) and c = number of j < i with aj = m}
    if ai > m then
        m := ai
        c := 1
    else if ai = m then c := c + 1
return (m, c)
~~~

A new maximum resets the count to 1; an equal value increments it; a smaller value changes nothing, so the invariant is preserved. At the end (i = n + 1) it describes the whole list. Trace: (3, 1) → (7, 1) → (7, 1) → (7, 2) → (7, 2) → (7, 3) → (7, 3); output (7, 3).

**4.** What does this procedure return for a positive integer n? Trace n = 37 and prove the loop terminates.

~~~text
procedure mystery(n: positive integer)
c := 0
while n > 0
    n := ⌊n/2⌋
    c := c + 1
return c
~~~

**Solution.** n goes 37 → 18 → 9 → 4 → 2 → 1 → 0, so c = 6. In general it returns the number of binary digits of n, which is ⌊log₂ n⌋ + 1 (37 = 100101 in binary has 6 digits). Each pass removes the last binary digit. Termination: n is a nonnegative integer and ⌊n/2⌋ < n for n ≥ 1, so n strictly decreases and must reach 0.

**5.** A student translates `interchange ai and aj` as two lines `ai := aj` followed by `aj := ai`. Run this on a1 = 4, a2 = 9 with i = 1, j = 2, explain the bug, and give two correct translations.

**Solution.** After `a1 := a2` both are 9; then `a2 := a1` keeps 9. Result 9, 9 instead of 9, 4: the first assignment destroyed the old a1 before it was used. Correct: with a temporary, `t := ai; ai := aj; aj := t`; or, in Python, the simultaneous assignment `a[i - 1], a[j - 1] = a[j - 1], a[i - 1]`, which evaluates both right-hand values before storing either.
