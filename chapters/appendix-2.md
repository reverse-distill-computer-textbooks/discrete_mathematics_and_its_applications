# Appendix 2 · Exponential and logarithmic functions

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

Exponentials count repeated multiplication; logarithms undo them. Both recur in growth of functions (Chapter 3), binary representation (Chapter 4), divide-and-conquer recurrences (Chapter 8) and tree heights (Chapter 11).

## Learning goals

- Define bˣ for integer, rational and real x, and justify the exponent rules.
- Sketch y = bˣ (b > 1 and 0 < b < 1) and its inverse y = log_b x.
- Prove the product, quotient, power and change-of-base rules for logarithms from the exponent rules.
- Compute exact integer quantities such as the number of bits of n, ⌊log₂ n⌋ + 1.
- Rank log n, n^ε, nᵏ and bⁿ by growth, with numbers and an argument.
- Solve exponential and logarithmic equations and compound-growth problems.

## Use inverse functions to move between scales

For a positive base b different from 1, the logarithm log_b x is the exponent y satisfying b^y = x. The real logarithm therefore requires x > 0. For b > 1, larger inputs give larger outputs; for 0 < b < 1, the direction reverses. Products become sums and powers become multipliers: log_b(xy) = log_b x + log_b y, and log_b(x^k) = k log_b x for positive x. There is no analogous rule turning the log of a sum into the sum of logs. Change base using log_b x = log_c x / log_c b, with valid bases.

### Exponents: from integers to real numbers

```text
Positive integer n:   bⁿ = b·b·…·b  (n factors)              any real b
Zero, negative:       b⁰ = 1,  b⁻ⁿ = 1/bⁿ                     b ≠ 0
Rational m/n (n ≥ 1): b^(m/n) = (ⁿ√b)^m = ⁿ√(b^m)             b > 0
Real x:               bˣ = limit of b^r as rationals r → x    b > 0
```

Each layer is forced by wanting bᵐ·bⁿ = b^(m+n) to keep holding. Putting n = 0 gives bᵐ·b⁰ = bᵐ, so b⁰ = 1; putting n = −m gives bᵐ·b⁻ᵐ = b⁰ = 1, so b⁻ᵐ = 1/bᵐ. Wanting (b^(1/n))ⁿ = b makes b^(1/n) the positive n-th root. The value of b^(m/n) does not depend on how the fraction is written: if m/n = p/q, both candidates are positive numbers whose (nq)-th power is b^(mq) = b^(np), and positive roots are unique.

The base must be positive for fractional exponents: 1/3 suggests (−8)^(1/3) = −2, but 2/6 is the same fraction and ⁶√((−8)²) = ⁶√64 = 2. For irrational x and b > 1, bˣ is the least upper bound of {b^r : r rational, r < x} (completeness, Appendix 1); all rules survive this limit.

### Exponent rules with justification

For b, c > 0 and real x, y:

```text
(E1) bˣ·b^y = b^(x+y)      (E2) bˣ/b^y = b^(x−y)      (E3) (bˣ)^y = b^(xy)
(E4) (bc)ˣ = bˣcˣ          (E5) bˣ > 0
(E6) x < y ⇒ bˣ < b^y if b > 1,   bˣ > b^y if 0 < b < 1
```

For positive integers: (E1) m factors then n factors is m + n factors; (E3) n blocks of m factors is mn factors; (E4) regroup (bc)(bc)…(bc) by commutativity; (E2) is (E1) with −y. (E6) for b > 1: b^y = bˣ·b^(y−x) and b^(y−x) > 1. The other exponents follow from the forced definitions and limits.

### The function f(x) = bˣ and its graph

Domain ℝ, range (0, ∞), through (0, 1) and (1, b), never touching the x-axis. Increasing for b > 1 (growth), decreasing for 0 < b < 1 (decay); since (1/b)ˣ = b⁻ˣ, the two graphs are mirror images in the y-axis.

```text
x        −3      −2     −1    0    1     2     3      10
2ˣ       0.125   0.25   0.5   1    2     4     8      1024
(1/2)ˣ   8       4      2     1    0.5   0.25  0.125  0.000977
```

Being strictly monotone, f is one-to-one with inverse log_b : (0, ∞) → ℝ. The graph of y = log_b x is the reflection of y = bˣ in the line y = x: through (1, 0) and (b, 1), the y-axis a vertical asymptote, and for b > 1 unbounded but very slow.

### Logarithms: definition and the two inverse identities

**Definition.** For b > 0, b ≠ 1 and x > 0, log_b x is the unique real y with b^y = x.

```text
b^(log_b x) = x  (x > 0)      log_b(b^y) = y  (all y)      log_b 1 = 0,  log_b b = 1
```

Examples: log₂ 32 = 5; log₃(1/9) = −2; log₈ 2 = 1/3; log₁₀ 0.001 = −3. log_b 0 and log_b(−5) are undefined; base 1 is excluded since 1^y = 1 for every y.

### Logarithm rules, proved from the exponent rules

For b > 0, b ≠ 1, x, y > 0 and real r:

```text
(L1) log_b(xy) = log_b x + log_b y        (L2) log_b(x/y) = log_b x − log_b y
(L3) log_b(x^r) = r·log_b x               (L4) b > 1: log_b x < log_b y ⟺ x < y
```

**Proof.** Let u = log_b x, v = log_b y, so bᵘ = x and bᵛ = y. (L1): b^(u+v) = bᵘbᵛ = xy by (E1), so log_b(xy) = u + v. (L2): b^(u−v) = x/y by (E2). (L3): x^r = (bᵘ)^r = b^(ur) by (E3), so log_b(x^r) = ru. (L4): if u < v then x < y by (E6); if x < y but u ≥ v, (E6) would give x ≥ y. ∎

Each log rule is an exponent rule read backwards.

### Change of base and a useful swap identity

**Change of base.** log_b x = log_a x / log_a b for valid bases a, b and x > 0.

**Proof.** Let y = log_b x, so b^y = x. Apply log_a and (L3): y·log_a b = log_a x, and log_a b ≠ 0 since b ≠ 1. ∎

- All log functions are constant multiples of each other: log₂ x ≈ 3.3219·log₁₀ x ≈ 1.4427·ln x. Hence O(log n) needs no base (Chapter 3).
- log_b a · log_a b = 1; for example log₄ 8 = log₂ 8 / log₂ 4 = 3/2.
- **Swap identity:** a^(log_b c) = c^(log_b a), since both sides have log_b equal to (log_b a)(log_b c). It turns 3^(log₂ n) into n^(log₂ 3) ≈ n^1.585 in recurrence solutions (Chapter 8). Check at n = 1024: both sides equal 3¹⁰ = 59049.

### Worked example A2.1 — evaluating and simplifying

Compute E = log₂ 48 − log₂ 3 + log₉ 27 and simplify F = 2^(3 log₂ 5 − 1).

```text
log₂ 48 − log₂ 3 = log₂ 16 = 4                     (L2)
log₉ 27 = log₃ 27 / log₃ 9 = 3/2                   change of base
E = 11/2

3 log₂ 5 − 1 = log₂ 125 − log₂ 2 = log₂(125/2)     (L3), (L2)
F = 2^(log₂(125/2)) = 62.5                         inverse identity
```

Check: 9^(3/2) = 27, and log₂ 62.5 ≈ 5.966 ≈ 3·2.3219 − 1.

### Solving exponential and logarithmic equations

(1) Write both sides with one base and equate exponents (bˣ is one-to-one); (2) otherwise take logs; (3) for sums of powers substitute u = bˣ > 0; (4) for log equations combine, exponentiate, and **check each candidate in the original equation**, because combining logs enlarges the domain.

### Worked example A2.2 — three equations

(a) 5^(x+1) = 8ˣ. Taking ln: (x + 1) ln 5 = x ln 8, so x = ln 5 / (ln 8 − ln 5) ≈ 1.6094/0.4700 ≈ 3.424. Check with the unrounded x = 3.42431: 5^(x+1) ≈ 8ˣ ≈ 1237.26.

(b) 9ˣ − 4·3ˣ + 3 = 0. With u = 3ˣ: u² − 4u + 3 = (u − 1)(u − 3) = 0, so x = 0 or x = 1 (check: 1 − 4 + 3 = 0, 9 − 12 + 3 = 0).

(c) log₂ x + log₂(x − 2) = 3, domain x > 2. Then x(x − 2) = 8, (x − 4)(x + 2) = 0. Reject x = −2 (outside the domain); x = 4 gives 2 + 1 = 3. Answer: x = 4.

### Compound growth

```text
P(1 + r)ᵗ              growth by factor 1 + r per period (r < 0: decay)
P(1 + r/m)^(m·t)       annual rate r compounded m times a year
P·e^(r·t)              continuous compounding, the limit as m → ∞
t = ln k / ln(1 + r)   periods to multiply by k (round UP); rule of 72: ≈ 72/(100r)
```

e ≈ 2.71828 is the limit of (1 + 1/m)ᵐ. The time formula is P(1 + r)ᵗ = kP solved with (L3).

### Worked example A2.3 — growth and doubling

€1000 at 6% a year for 10 years: monthly 1000·1.005¹²⁰ ≈ 1819.40; continuous 1000·e^0.6 ≈ 1822.12. Doubling with annual compounding takes ln 2 / ln 1.06 ≈ 11.90, so 12 whole years; the rule of 72 also gives 72/6 = 12. Growth by 25% of the *current* value (the drill below) is multiplicative; adding 25% of the *starting* value each step is linear, P(1 + 0.25t).

## Recognize an exact size bound before rounding

A step that halves a positive problem size n repeatedly needs roughly log₂ n levels to reach one element; as an upper bound with ceiling-halving, use ⌈log₂ n⌉. For n=9 the sizes 9,5,3,2,1 take four steps. Conversely, k independent binary choices can distinguish 2^k outcomes. Encoding 150 identifiers in a fixed-width field requires eight bits, since 2^7 = 128 and 2^8 = 256. Logarithm bases often differ only by a multiplicative constant in asymptotic notation, but base and rounding are significant in an exact address-width or capacity calculation.

**Why / when:** Use exponentials for repeated multiplication, logs for solving a multiplicative depth or quantity bound, and integer inequalities when a rounded result must fit.

### Conventions in computing

lg n (and plain log n in most CS texts) means log₂ n: bits, halvings, tree heights. ln n = logₑ n: calculus and continuous growth (harmonic numbers Hₙ ≈ ln n). log₁₀ counts decimal digits. Calculators use log for log₁₀; some maths texts use it for ln. Inside O( ) the base does not matter; in an exponent it does: 2^(log₂ n) = n but 2^(log₄ n) = √n, and 4ⁿ is not O(2ⁿ).

### Floor and ceiling of logarithms: bits needed to write n

**Theorem.** A positive integer n has ⌊log₂ n⌋ + 1 = ⌈log₂(n + 1)⌉ binary digits.

**Proof.** n has k bits exactly when 2^(k−1) ≤ n < 2ᵏ. By (L4), k − 1 ≤ log₂ n < k, so ⌊log₂ n⌋ = k − 1. Also 2^(k−1) < n + 1 ≤ 2ᵏ gives ⌈log₂(n + 1)⌉ = k. ∎

```text
decimal digits of n                         ⌊log₁₀ n⌋ + 1
fewest bits to label N items (N ≥ 2)        ⌈log₂ N⌉      150 items → 8
halvings n → ⌊n/2⌋ until 1                  ⌊log₂ n⌋      9 → 4 → 2 → 1: 3
halvings n → ⌈n/2⌉ until 1                  ⌈log₂ n⌉      9 → 5 → 3 → 2 → 1: 4
```

Trap: ⌈log₂ n⌉ is not the bit count: n = 8 = 1000₂ has 4 bits but ⌈log₂ 8⌉ = 3. The two differ exactly at powers of 2. In code, avoid floating-point logs for exact answers: Python's math.log(1000, 10) is 2.9999999999999996, whose floor is 2.

```python
import math

for n in [1, 7, 8, 150, 1000, 10**6]:
    bits = n.bit_length()                      # exact floor(log2 n) + 1
    assert bits == math.floor(math.log2(n)) + 1 == math.ceil(math.log2(n + 1))
    print(n, bits, len(str(n)))                # n, bits, decimal digits

print(math.log(1000, 10))                      # 2.9999999999999996 (float trap)
print((150 - 1).bit_length())                  # 8 = ceil(log2 150), label width
```

Output: `1 1 1`, `7 3 1`, `8 4 1`, `150 8 3`, `1000 10 4`, `1000000 20 7`, `2.9999999999999996`, `8`.

### Worked example A2.4 — bits and digits

(a) Bits of 1,000,000: 2¹⁹ = 524,288 ≤ 10⁶ < 2²⁰ = 1,048,576, so 19 + 1 = 20 bits.

(b) Decimal digits of 2¹⁰⁰: ⌊100·log₁₀ 2⌋ + 1 = ⌊30.103⌋ + 1 = 31 (exactly: 2¹⁰⁰ = 1267650600228229401496703205376).

### Growth comparisons

For fixed ε with 0 < ε < 1, k > 1 and b > 1, eventually

```text
1 ≺ log n ≺ (log n)ᵏ ≺ n^ε ≺ n ≺ n log n ≺ nᵏ ≺ bⁿ ≺ n! ≺ nⁿ        f ≺ g means f/g → 0
```

```text
n       log₂ n   √n        n log₂ n     n²      digits of 2ⁿ
10      3.3      3.2       33           10²     4
1000    10.0     31.6      9,966        10⁶     302
10⁶     19.9     1000      ≈ 1.99·10⁷   10¹²    301,030
10⁹     29.9     31622.8   ≈ 2.99·10¹⁰  10¹⁸    301,029,996
```

"Eventually" can be very late:

```text
log₂ n vs n^0.1:  n = 2⁴⁰: 40 vs 16;  2⁵⁸: 58 vs 55.7;  2⁵⁹: 59 vs 59.7
                  n^0.1 wins only for n > about 4.9·10¹⁷ (apart from tiny n ≤ 2)
(log₂ n)² vs √n:  equal at n = 2¹⁶ (256 = 256); √n larger for all n > 2¹⁶
n¹⁰ vs 1.1ⁿ:      n = 600: 6.0·10²⁷ vs 6.8·10²⁴;  n = 686: 2.31·10²⁸ vs 2.49·10²⁸;
                  1.1ⁿ larger for every n ≥ 686
n² vs 2ⁿ:         equal at n = 2, 4; 9 > 8 at n = 3; 2ⁿ > n² for all n ≥ 5
```

**Why logs lose to powers.** Put n = 2ᵐ: (log₂ n)ᵏ = mᵏ and n^ε = 2^(εm), so the question becomes polynomial versus exponential in m. Going from m to m + 1 multiplies 2^(εm) by the fixed 2^ε > 1 but mᵏ by ((m + 1)/m)ᵏ → 1, so the exponential eventually gains a fixed factor per step. Similarly 2ⁿ > n² for n ≥ 5 by induction (Chapter 5): 2ⁿ⁺¹ > 2n² ≥ n² + 2n + 1 = (n + 1)², since n² ≥ 2n + 1 for n ≥ 3.

Also log(nᵏ) = k log n, so the log of a polynomial is Θ(log n); and log(n!) is Θ(n log n): n! ≤ nⁿ, and the top n/2 factors are each ≥ n/2, so (n/2) log(n/2) ≤ log n! ≤ n log n.

## Original drill

A process grows by 25% at each step. What expression gives the minimum whole steps for a threefold increase? **Answer:** ⌈log(3)/log(1.25)⌉ = 5, since 1.25^4 ≈ 2.44 and 1.25^5 ≈ 3.05. Adding 25% of the starting value every time would be a different model.

## Common mistakes / exam traps

1. **Sums.** log(x + y) has no rule; log x / log y ≠ log(x/y); (log x)² ≠ log(x²); (x + y)ⁿ ≠ xⁿ + yⁿ; bˣ + b^y does not combine.
2. **Towers and signs.** a^b^c = a^(b^c), so 2^(3²) = 512 but (2³)² = 64; −2² = −4.
3. **Domain.** log_b x needs x > 0, b > 0, b ≠ 1. Combining logs can admit roots such as x = −2 above; check them. log(x²) = 2 log |x| for x ≠ 0.
4. **Negative bases.** Fractional powers of negative numbers are ambiguous, so real exponents need b > 0.
5. **Bits.** Bits of n: ⌊log₂ n⌋ + 1. Labels for N items: ⌈log₂ N⌉. Derive the rounding from the inequality ("least k with 2ᵏ ≥ N" is a ceiling).
6. **Bases in big-O.** The base of a log is a constant factor, but 4ⁿ is not O(2ⁿ).
7. **Growth slips.** (log n)² ≺ √n (though it is larger for 4 ≤ n < 2¹⁶); log(n²) = Θ(log n); n¹⁰⁰ = O(1.01ⁿ). Small tables mislead.
8. **Additive vs multiplicative.** "5% each year" is 1.05ᵗ; "5% of the original each year" is 1 + 0.05t. Round whole periods up.
9. **Floating point.** floor(log(n)/log(b)) can be off by one at exact powers; use integer methods.

## Cheat sheet

```text
DEFINITIONS  b⁰ = 1, b⁻ⁿ = 1/bⁿ, b^(m/n) = ⁿ√(bᵐ) (b > 0);  y = log_b x ⟺ b^y = x
EXPONENTS    bˣb^y = b^(x+y)  bˣ/b^y = b^(x−y)  (bˣ)^y = b^(xy)  (bc)ˣ = bˣcˣ  bˣ > 0
LOGS         log_b(xy) = log_b x + log_b y     log_b(x/y) = log_b x − log_b y
             log_b(x^r) = r log_b x            log_b 1 = 0, log_b b = 1
             b^(log_b x) = x, log_b(b^y) = y   change of base: log_b x = log_a x / log_a b
             swap: a^(log_b c) = c^(log_b a)   3^(lg n) = n^(lg 3) ≈ n^1.585
COMPUTING    lg = log₂, ln = logₑ;  bits of n = ⌊lg n⌋ + 1 = ⌈lg(n+1)⌉
             digits = ⌊log₁₀ n⌋ + 1;  labels for N items: ⌈lg N⌉ bits
GROWTH       1 ≺ log n ≺ (log n)ᵏ ≺ n^ε ≺ n ≺ n log n ≺ nᵏ ≺ bⁿ ≺ n! ≺ nⁿ  (n = 2ᵐ trick)
EQUATIONS    same base → equate exponents; else take logs; u = bˣ; check log domains
COMPOUNDING  P(1+r)ᵗ, P(1 + r/m)^(mt), Pe^(rt);  t = ln k / ln(1+r), round up
```

## Practice problems with solutions

**1.** Evaluate: (a) log₄ 32; (b) log₂(1/8) + log₉ 27; (c) 8^(−2/3); (d) 10^(2 − log₁₀ 4).

**Solution.** (a) log₂ 32 / log₂ 4 = 5/2 (check: 4^(5/2) = 2⁵ = 32). (b) −3 + 3/2 = −3/2. (c) 1/(∛8)² = 1/4. (d) 10²/10^(log₁₀ 4) = 100/4 = 25.

**2.** Prove log_b(x/y) = log_b x − log_b y, and a^(log_b c) = c^(log_b a) for positive a, c.

**Solution.** With u = log_b x and v = log_b y, b^(u−v) = bᵘ/bᵛ = x/y, so log_b(x/y) = u − v by definition. For the swap identity, both sides are positive and log_b is one-to-one, so compare logs: by the power rule both equal (log_b a)(log_b c).

**3.** Solve (a) 4ˣ − 3·2^(x+1) + 8 = 0; (b) log₃(x + 1) − log₃(x − 1) = 1; (c) 2^(x²) = 8^(x+6).

**Solution.** (a) u = 2ˣ: u² − 6u + 8 = (u − 2)(u − 4) = 0, so x = 1 or 2 (check: 4 − 12 + 8 = 0, 16 − 24 + 8 = 0). (b) Domain x > 1. (x + 1)/(x − 1) = 3 gives x = 2, valid: log₃ 3 − log₃ 1 = 1. (c) 8^(x+6) = 2^(3x+18), so x² = 3x + 18, (x − 6)(x + 3) = 0: x = 6 or −3 (2³⁶ = 8¹²; 2⁹ = 8³ = 512).

**4.** (a) How many bits does 5000 have? (b) What field width gives distinct codes to 5000 objects? (c) Why would the answers differ for 4096?

**Solution.** (a) 2¹² = 4096 ≤ 5000 < 2¹³, so 13 bits. (b) Least k with 2ᵏ ≥ 5000 is 13 = ⌈log₂ 5000⌉. (c) Codes 0…4095 fit in 12 bits (⌈log₂ 4096⌉ = 12), but 4096 = 1 followed by twelve 0s needs 13 (⌊log₂ 4096⌋ + 1). The formulas differ exactly at powers of 2, because the largest label is N − 1, not N.

**5.** Order by growth: n/log₂ n, (log₂ n)³, 1.01ⁿ, n^0.01, 3^(log₂ n), √n·log₂ n, n¹⁰⁰.

**Solution.** (log₂ n)³ ≺ n^0.01 ≺ √n·log₂ n ≺ n/log₂ n ≺ 3^(log₂ n) ≺ n¹⁰⁰ ≺ 1.01ⁿ. With n = 2ᵐ, (log₂ n)³ = m³ against 2^(0.01m): exponential in m wins, though (apart from the trivial n = 2) only from m = 3537 on, by computation: astronomically late. The ratio of √n log n to n/log n is (log n)²/√n → 0. By the swap identity 3^(log₂ n) = n^(log₂ 3) ≈ n^1.585, a fixed power above n/log n and far below n¹⁰⁰; any polynomial is eventually below 1.01ⁿ.

**6.** A town of 20,000 grows 3% a year. (a) When does it first exceed 30,000? (b) What annual rate matches continuous growth at 5%? (c) Compare with adding 600 people a year.

**Solution.** (a) 1.03ᵗ > 1.5 needs t > ln 1.5 / ln 1.03 ≈ 13.72, so 14 years (1.03¹³ ≈ 1.4685 gives about 29,371; 1.03¹⁴ ≈ 1.5126 gives about 30,252). (b) e^0.05 ≈ 1.05127, about 5.127%. (c) 20,000 + 600t > 30,000 needs t > 16.67: 17 years. The multiplicative model is faster because each 3% is taken of a larger population.
