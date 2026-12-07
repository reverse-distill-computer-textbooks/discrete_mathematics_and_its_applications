# Appendix 2 · Exponential and logarithmic functions

Original study notes aligned to the [eighth-edition contents](https://dep.fie.umich.mx/~lromero/md/Discrete_Mathematics_and_Its_Applications_8th_Edition_Rosen.pdf#page=6). Examples and drills are independent.

## Use inverse functions to move between scales

For a positive base b different from 1, the logarithm log_b x is the exponent y satisfying b^y = x. The real logarithm therefore requires x > 0. For b > 1, larger inputs give larger outputs; for 0 < b < 1, the direction reverses. Products become sums and powers become multipliers: log_b(xy) = log_b x + log_b y, and log_b(x^k) = k log_b x for positive x. There is no analogous rule turning the log of a sum into the sum of logs. Change base using log_b x = log_c x / log_c b, with valid bases.

## Recognize an exact size bound before rounding

A step that halves a positive problem size n repeatedly needs roughly log₂ n levels to reach one element; as an upper bound with ceiling-halving, use ⌈log₂ n⌉. For n=9 the sizes 9,5,3,2,1 take four steps. Conversely, k independent binary choices can distinguish 2^k outcomes. Encoding 150 identifiers in a fixed-width field requires eight bits, since 2^7 = 128 and 2^8 = 256. Logarithm bases often differ only by a multiplicative constant in asymptotic notation, but base and rounding are significant in an exact address-width or capacity calculation.

**Why / when:** Use exponentials for repeated multiplication, logs for solving a multiplicative depth or quantity bound, and integer inequalities when a rounded result must fit.

## Original drill

A process grows by 25% at each step. What expression gives the minimum whole steps for a threefold increase? **Answer:** ⌈log(3)/log(1.25)⌉ = 5, since 1.25^4 ≈ 2.44 and 1.25^5 ≈ 3.05. Adding 25% of the starting value every time would be a different model.
