# Appendix 1 · Axioms for real numbers and positive integers

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

An axiom is a starting promise of a mathematical model, not a claim proved by the model. Distinguish field rules for arithmetic, order rules for inequalities, and assumptions concerning positive integers. Several elementary methods in the main chapters rely on these layers without naming each axiom every time.

## Real arithmetic and ordered comparisons

Addition and multiplication are associative and commutative, multiplication distributes over addition, and there are additive and multiplicative identities. Each real has an additive inverse; only a nonzero real has a multiplicative inverse. The condition is essential: from 0·x = 0 and 0·y = 0, cancelling the zero factor gives an invalid argument for x = y. To justify cancellation of ab = ac under a ≠ 0, multiply both sides by the inverse of a.

Order is compatible with adding the same quantity to both sides or multiplying both sides by a positive quantity. Multiplying by a negative quantity reverses strict inequality: from x < 3 infer −2x > −6. The least-upper-bound property distinguishes the reals from ordered subfields such as the rationals. A bounded nonempty subset may have a supremum even if it never attains it; for example, (0, 1) has supremum 1 but no greatest member.

## Positive integers and induction

The order on positive integers has a least-element principle: each nonempty subset has a least member. This supports contradiction by least counterexample and is not a blanket rule for subsets of real numbers. In a proof about a sequence defined for integers n ≥ 1, establish the case n=1, then justify the step from n to n+1; without the base, the implication gives no reachable first member.

**Why / when:** Track exactly which rule authorizes a proof step when division, optimization with bounds or induction is involved.

## Original drill

If S is the set of positive rational numbers smaller than 1, does the fact that S is bounded give both a maximum and a least element? **Answer:** No. Its supremum is 1, which is outside S, and every member has another positive rational half as large. The least-element property was for positive integers.
