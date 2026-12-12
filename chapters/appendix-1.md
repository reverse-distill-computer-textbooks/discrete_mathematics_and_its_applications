# Appendix 1 · Axioms for real numbers and positive integers

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

An axiom is a starting promise of a mathematical model, not a claim proved by the model. Distinguish field rules for arithmetic, order rules for inequalities, and assumptions concerning positive integers. Several elementary methods in the main chapters rely on these layers without naming each axiom every time.

## Learning goals

- State the field axioms, the order axioms and the completeness property of ℝ, and say which one a given algebra step uses.
- Prove basic facts such as x·0 = 0, (−x)(−y) = xy, 1 > 0 and "multiplying by a negative reverses an inequality" directly from the axioms.
- Use the least-upper-bound property, including to prove the Archimedean property.
- State the axioms for the positive integers, including the well-ordering property and the induction axiom, and prove that each of these two principles implies the other.
- Write a proof by least counterexample and recognise when well-ordering does not apply (ℤ, ℚ⁺, ℝ⁺).

## Real arithmetic and ordered comparisons

Addition and multiplication are associative and commutative, multiplication distributes over addition, and there are additive and multiplicative identities. Each real has an additive inverse; only a nonzero real has a multiplicative inverse. The condition is essential: from 0·x = 0 and 0·y = 0, cancelling the zero factor gives an invalid argument for x = y. To justify cancellation of ab = ac under a ≠ 0, multiply both sides by the inverse of a.

Order is compatible with adding the same quantity to both sides or multiplying both sides by a positive quantity. Multiplying by a negative quantity reverses strict inequality: from x < 3 infer −2x > −6. The least-upper-bound property distinguishes the reals from ordered subfields such as the rationals. A bounded nonempty subset may have a supremum even if it never attains it; for example, (0, 1) has supremum 1 but no greatest member.

### The field axioms

The list below is a standard formulation (books differ slightly in wording and in whether closure is listed separately). For all real numbers x, y, z:

```text
Closure            x + y and x·y are real numbers
Associative        (x + y) + z = x + (y + z)          (x·y)·z = x·(y·z)
Commutative        x + y = y + x                      x·y = y·x
Distributive       x·(y + z) = x·y + x·z
Additive identity  there is a real 0 with x + 0 = x for every x
Mult. identity     there is a real 1 ≠ 0 with x·1 = x for every x
Additive inverse   for each x there is a real −x with x + (−x) = 0
Mult. inverse      for each x ≠ 0 there is a real 1/x with x·(1/x) = 1
```

Subtraction and division are defined from these: x − y means x + (−y), and x/y means x·(1/y), defined only for y ≠ 0. Any set with two operations satisfying this list is a **field**: ℚ, ℝ and ℂ are fields, ℤ is not (2 has no multiplicative inverse in ℤ), and the integers modulo a prime p form a finite field (Chapter 4).

### The order axioms

There is a relation < on ℝ such that for all x, y, z:

```text
Trichotomy                 exactly one of x < y, x = y, y < x holds
Transitivity               if x < y and y < z then x < z
Additive compatibility     if x < y then x + z < y + z
Multiplicative compat.     if x < y and 0 < z then x·z < y·z
```

x > y means y < x; x ≤ y means x < y or x = y. Some books state multiplicative compatibility as "if 0 < x and 0 < y then 0 < xy"; given the other axioms the two versions are equivalent. A field with an order satisfying these axioms is an **ordered field**; ℚ and ℝ are ordered fields, ℂ cannot be ordered (see the fact x² > 0 below, applied to i).

### Completeness (least-upper-bound property)

A real u is an **upper bound** of a set S ⊆ ℝ if s ≤ u for every s ∈ S. A **least upper bound** (supremum, sup S) is an upper bound that is ≤ every other upper bound. Greatest lower bound (infimum) is defined symmetrically.

**Completeness axiom.** Every nonempty set of real numbers that is bounded above has a least upper bound in ℝ.

The supremum need not belong to the set: sup (0, 1) = 1 ∉ (0, 1), while sup [0, 1] = 1 is the maximum. ℚ satisfies the field and order axioms but not completeness: S = {q ∈ ℚ | q > 0 and q² < 2} is bounded above (by 2, say) but has no least upper bound among the rationals, because its supremum in ℝ is √2, which is irrational.

### Proving basic facts from the axioms

Each step below cites one axiom or an earlier fact. Exams ask for exactly this: a short chain in which every step is justified.

**Fact 1 (uniqueness).** The additive identity is unique, and each x has exactly one additive inverse.
*Proof.* If 0 and 0′ are both additive identities, then 0 = 0 + 0′ (0′ is an identity) = 0′ + 0 (commutative) = 0′ (0 is an identity). If y and y′ are both additive inverses of x, then y = y + 0 = y + (x + y′) = (y + x) + y′ = 0 + y′ = y′, using identity, inverse, associativity, commutativity with inverse, and identity. ∎ The same arguments show 1 and 1/x are unique.

**Fact 2.** x·0 = 0 for every x.
*Proof.* x·0 = x·(0 + 0) (additive identity) = x·0 + x·0 (distributive). Add −(x·0) to both sides: 0 = (x·0 + x·0) + (−(x·0)) = x·0 + (x·0 + (−(x·0))) (associative) = x·0 + 0 (inverse) = x·0 (identity). ∎

**Fact 3.** (−1)·x = −x and −(−x) = x.
*Proof.* x + (−1)·x = 1·x + (−1)·x (mult. identity, commutative) = (1 + (−1))·x (distributive) = 0·x = 0 (inverse, Fact 2). So (−1)·x is an additive inverse of x, and by uniqueness (Fact 1) it equals −x. For the second: x + (−x) = 0 says that x is an additive inverse of −x, so x = −(−x) by uniqueness. ∎

**Fact 4.** If xy = 0 then x = 0 or y = 0. (Hence cancellation: if x ≠ 0 and xy = xz then y = z.)
*Proof.* Suppose xy = 0 and x ≠ 0. Then y = 1·y = ((1/x)·x)·y = (1/x)·(xy) = (1/x)·0 = 0. For cancellation, xy = xz gives x(y − z) = 0 by distributivity, and x ≠ 0 forces y − z = 0, so y = z. ∎

**Fact 5.** x < y if and only if 0 < y − x.
*Proof.* Add −x to both sides (additive compatibility) in each direction: x < y ⇒ x + (−x) < y + (−x), i.e. 0 < y − x; and 0 < y − x ⇒ 0 + x < (y − x) + x = y. ∎

**Fact 6.** If x < y and z < 0, then xz > yz. (Multiplying by a negative reverses the inequality.)
*Proof.* From z < 0, Fact 5 gives 0 < 0 − z = −z. From x < y and 0 < −z, multiplicative compatibility gives x(−z) < y(−z), i.e. −xz < −yz (Fact 3 and associativity/commutativity). Adding xz + yz to both sides gives yz < xz. ∎

**Fact 7.** If x ≠ 0 then x² > 0. In particular 1 > 0.
*Proof.* By trichotomy, x > 0 or x < 0. If x > 0, multiply 0 < x by x > 0: 0·x < x·x, so 0 < x² (Fact 2). If x < 0, then 0 < −x (Fact 5), and the same argument gives 0 < (−x)(−x) = x² (Worked example A1.1 below). Finally 1 = 1·1 = 1² and 1 ≠ 0, so 1 > 0. ∎

### Worked example A1.1 — (−x)(−y) = xy with every step justified

```text
(−x)(−y) = ((−1)·x)·((−1)·y)        Fact 3, twice
         = ((−1)·(−1))·(x·y)        associative and commutative laws for ·
         = (−(−1))·(x·y)            Fact 3 with x replaced by −1
         = 1·(x·y)                  Fact 3: −(−1) = 1
         = x·y                      multiplicative identity (with commutativity)
```

So "negative times negative is positive" is a theorem, not an extra rule.

### Worked example A1.2 — the Archimedean property from completeness

**Claim.** For every real x there is a positive integer n with n > x.
*Proof.* Suppose not: then some real x satisfies n ≤ x for all n ∈ ℤ⁺, so ℤ⁺ is nonempty and bounded above. By completeness it has a least upper bound s. Since s − 1 < s, the number s − 1 is not an upper bound, so some positive integer m has m > s − 1. Then m + 1 > s, and m + 1 is a positive integer, contradicting that s is an upper bound of ℤ⁺. ∎

Consequence: for every ε > 0 there is n ∈ ℤ⁺ with 1/n < ε (take n > 1/ε and multiply both sides by the positive number ε/n). This is why sup{1 − 1/n | n ∈ ℤ⁺} = 1 (Practice problem 4). ℚ also has the Archimedean property, so this property alone does not characterise ℝ; completeness does.

## Positive integers and induction

The order on positive integers has a least-element principle: each nonempty subset has a least member. This supports contradiction by least counterexample and is not a blanket rule for subsets of real numbers. In a proof about a sequence defined for integers n ≥ 1, establish the case n=1, then justify the step from n to n+1; without the base, the implication gives no reachable first member.

### Axioms for the positive integers

A standard list (inside ℝ, with the usual + and ·; the book's phrasing may differ):

```text
Axiom 1  1 is a positive integer.
Axiom 2  If n is a positive integer, then n + 1 (its successor) is a positive integer.
Axiom 3  Every positive integer other than 1 is the successor of a positive integer.
Axiom 4  Well-ordering property: every nonempty set of positive integers has a least element.
Induction axiom  If S is a set of positive integers with 1 ∈ S, and n ∈ S implies n + 1 ∈ S,
                 then S is the set of all positive integers.
```

Well-ordering and induction are interchangeable: take either as an axiom and the other becomes a theorem. Strong induction is a third equivalent form (Chapter 5).

**Theorem (well-ordering ⇒ induction).** Assume Axioms 1–4. Let S ⊆ ℤ⁺ with 1 ∈ S and n ∈ S ⇒ n + 1 ∈ S. Then S = ℤ⁺.
*Proof.* Suppose S ≠ ℤ⁺. Then T = ℤ⁺ − S is nonempty, so by well-ordering it has a least element m. Since 1 ∈ S, m ≠ 1, so by Axiom 3, m = k + 1 for some positive integer k. As k < m and m is least in T, k ∉ T, so k ∈ S. The inductive hypothesis gives k + 1 = m ∈ S, contradicting m ∈ T. ∎

**Theorem (induction ⇒ well-ordering).** Assume the induction axiom (in its strong form, which follows from it). Let A ⊆ ℤ⁺ have no least element; we show A = ∅.
*Proof.* Let P(n) be "none of 1, 2, …, n is in A". P(1): if 1 ∈ A it would be least (no positive integer is below 1, see the next fact), so 1 ∉ A. Step: assume P(n). If n + 1 ∈ A, it would be the least element of A, since 1, …, n are not in A; so n + 1 ∉ A and P(n + 1) holds. By induction P(n) holds for all n, so A has no elements. Hence every nonempty subset of ℤ⁺ has a least element. ∎

**Fact 8.** Every positive integer n satisfies n ≥ 1, and no integer lies strictly between n and n + 1.
*Proof of the first part by induction.* Let S = {n ∈ ℤ⁺ | n ≥ 1}. 1 ∈ S. If n ≥ 1 then n + 1 ≥ 1 + 1 > 1 (since 1 > 0, Fact 7), so n + 1 ∈ S. By the induction axiom S = ℤ⁺. ∎ In particular there is no positive integer in (0, 1). The second part is proved the same way (induction on n). These facts are used silently whenever we say "the least positive integer with property P" or step from m to m − 1.

### Worked example A1.3 — least counterexample versus induction

**Claim.** 2ⁿ > n for every positive integer n.

*Proof by well-ordering (least counterexample).* Suppose the claim fails. Then C = {n ∈ ℤ⁺ | 2ⁿ ≤ n} is nonempty and has a least element m. m ≠ 1 because 2¹ = 2 > 1. So m − 1 is a positive integer not in C, i.e. 2^(m−1) > m − 1, hence 2^(m−1) ≥ m (both are integers). Then 2ᵐ = 2·2^(m−1) ≥ 2m = m + m ≥ m + 1 > m, so m ∉ C. Contradiction. ∎

*Proof by induction.* Base: 2¹ = 2 > 1. Step: if 2ⁿ > n then 2ⁿ⁺¹ = 2·2ⁿ > 2n = n + n ≥ n + 1. ∎

The two proofs contain the same inequality; the least-counterexample version simply runs the inductive step in reverse.

### Where well-ordering fails

- ℤ has no least element (for any m, m − 1 is smaller).
- ℚ⁺ and ℝ⁺ have no least element (for any x > 0, x/2 is smaller and positive). This is the content of the drill below.
- ℕ = {0, 1, 2, …} and any set {a, a + 1, a + 2, …} of integers bounded below are well-ordered (shift by a constant), which is why induction may start at any integer.

**Why / when:** Track exactly which rule authorizes a proof step when division, optimization with bounds or induction is involved.

## Original drill

If S is the set of positive rational numbers smaller than 1, does the fact that S is bounded give both a maximum and a least element? **Answer:** No. Its supremum is 1, which is outside S, and every member has another positive rational half as large. The least-element property was for positive integers.

## Common mistakes / exam traps

- **Dividing by something that might be 0.** Cancellation needs a nonzero factor (Fact 4). The classic fake proof of 1 = 2 divides by a − b where a = b.
- **Using a fact before proving it.** When asked to prove from the axioms, "−(−x) = x" or "1 > 0" are not free; they are Facts 3 and 7.
- **Multiplying an inequality by an expression of unknown sign.** x < y does not give xz < yz unless z > 0; split into cases.
- **Confusing supremum with maximum.** A supremum need not be in the set; a maximum must be.
- **Assuming completeness for ℚ.** ℚ is an ordered field without the least-upper-bound property.
- **Applying well-ordering to sets that are not bounded below in ℤ or to rationals/reals.**
- **Least-counterexample proofs that forget the smallest case.** You must rule out m = 1 (or the starting value) before using m − 1.
- **Induction without a base case,** or with a step that only works from n ≥ 2 while the base is n = 1.

## Cheat sheet

```text
FIELD       closure; assoc.; comm.; x(y+z) = xy + xz; 0, 1 (1 ≠ 0); −x; 1/x for x ≠ 0
ORDER       trichotomy; transitivity; x<y ⇒ x+z<y+z; x<y ∧ z>0 ⇒ xz<yz
COMPLETE    nonempty + bounded above ⇒ has a least upper bound (fails in ℚ)
FACTS       x·0 = 0;  (−1)x = −x;  −(−x) = x;  (−x)(−y) = xy;  xy = 0 ⇒ x=0 ∨ y=0
            x<y ⇔ 0<y−x;  x<y ∧ z<0 ⇒ xz>yz;  x≠0 ⇒ x²>0;  1 > 0
ARCHIMEDEAN ∀x ∃n∈ℤ⁺ n > x;  ∀ε>0 ∃n 1/n < ε
POS. INTS   1 ∈ ℤ⁺;  n ∈ ℤ⁺ ⇒ n+1 ∈ ℤ⁺;  n ≠ 1 ⇒ n = m+1;  well-ordering;  induction
            well-ordering ⇔ induction ⇔ strong induction
LEAST CE    assume a counterexample exists, take the least m, rule out m = base,
            use m−1 (not a counterexample) to show m is not one either
```

## Practice problems with solutions

**1.** Prove from the field axioms and Facts 1–3 that −(x + y) = (−x) + (−y).

**Solution.** It suffices (Fact 1, uniqueness of inverses) to show (x + y) + ((−x) + (−y)) = 0. Using associativity and commutativity of + to regroup: (x + y) + ((−x) + (−y)) = (x + (−x)) + (y + (−y)) = 0 + 0 = 0 (additive inverse, then additive identity). Hence (−x) + (−y) is the additive inverse of x + y, i.e. −(x + y). Alternatively: −(x + y) = (−1)(x + y) = (−1)x + (−1)y = (−x) + (−y) by Fact 3 and distributivity.

**2.** Prove: if x < y then −y < −x. Then prove: if 0 < x < y then 0 < 1/y < 1/x.

**Solution.** Add (−x) + (−y) to both sides of x < y (additive compatibility): x + (−x) + (−y) < y + (−x) + (−y), which simplifies (associativity, commutativity, inverse, identity) to −y < −x. For the second claim, first show 1/x > 0. It is not 0, because x·0 = 0 ≠ 1 = x·(1/x). If it were negative, Fact 6 applied to 0 < x with z = 1/x would give 0·(1/x) > x·(1/x), i.e. 0 > 1, contradicting Fact 7. So 1/x > 0, likewise 1/y > 0, and 1/(xy) = (1/x)(1/y) > 0 by multiplicative compatibility. Multiply x < y by the positive number 1/(xy): x/(xy) < y/(xy), i.e. 1/y < 1/x.

**3.** Find the flaw: "Let a = b. Then a² = ab, so a² − b² = ab − b², so (a + b)(a − b) = b(a − b), so a + b = b, so 2b = b, so 2 = 1."

**Solution.** The step from (a + b)(a − b) = b(a − b) to a + b = b cancels the factor a − b, which equals 0 because a = b. Cancellation (Fact 4) requires a nonzero factor; with a zero factor both sides are 0 and nothing follows. (The last step, dividing 2b = b by b, also fails if b = 0.)

**4.** Show that the set S = {1 − 1/n | n ∈ ℤ⁺} has supremum 1 but no maximum.

**Solution.** 1 is an upper bound, since 1/n > 0 gives 1 − 1/n < 1 for every n. It is the least one: let u < 1. By the Archimedean property choose n with 1/n < 1 − u; then 1 − 1/n > u, so u is not an upper bound. Hence sup S = 1. There is no maximum: every element 1 − 1/n is smaller than 1 − 1/(n + 1), which is also in S (and 1 itself is not of the form 1 − 1/n). The first elements are 0, 0.5, 0.666…, 0.75, 0.8, ….

**5.** Using the well-ordering property (least counterexample), prove that 6 divides n³ − n for every positive integer n.

**Solution.** Suppose not, and let m be the least positive integer for which 6 ∤ m³ − m. m ≠ 1, since 1 − 1 = 0 is divisible by 6. So k = m − 1 is a positive integer with 6 | k³ − k. Now m³ − m = (k + 1)³ − (k + 1) = (k³ − k) + 3k² + 3k = (k³ − k) + 3k(k + 1). One of k, k + 1 is even, so 3k(k + 1) is a multiple of 6. Therefore m³ − m is a sum of two multiples of 6, hence a multiple of 6: contradiction. (Checked numerically for n up to 500.)

**6.** Assume the induction axiom and Axioms 1–3. Prove that n! ≥ 2ⁿ⁻¹ for every positive integer n, and explain why the same proof could be rewritten using well-ordering.

**Solution.** Base: 1! = 1 = 2⁰. Step: assume n! ≥ 2ⁿ⁻¹. Then (n + 1)! = (n + 1)·n! ≥ (n + 1)·2ⁿ⁻¹ ≥ 2·2ⁿ⁻¹ = 2ⁿ, using n + 1 ≥ 2 (Fact 8 gives n ≥ 1) and multiplicative compatibility with the positive number 2ⁿ⁻¹. By the induction axiom the set of n satisfying the inequality is all of ℤ⁺. Rewritten with well-ordering: if a least failing m existed, m ≠ 1 by the base computation, m − 1 satisfies the inequality, and the same chain of inequalities shows m satisfies it too, a contradiction. The two principles are equivalent, as proved above.
