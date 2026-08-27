---
name: cp-review
description: Reviews competitive programming solutions (CodeChef/Codeforces style) for implementation precision, possible speedups, and a cleaner/shorter rewrite, read-only — never fetches problems, runs tests, or edits code. Use when the user asks to review a solution file.
---

# CP Review

Read-only review of competitive programming solutions in this workspace (`A.cpp`, `B.cpp`, ...). Three lenses: **implementation precision**, **speedup opportunities**, and **simplification** (cleaner, shorter, easier-to-debug code).

## Hard constraints

- **Read-only.** Do not edit, reformat, refactor, or scaffold any file. Findings go in the reply only.
- **No upstream access.** Do not fetch the problem statement, samples, or constraints from CodeChef/Codeforces or anywhere else. Judge only from the code plus whatever context the user supplies in their message.
- **No execution.** Do not compile, run, or test. No writing test files or drivers, even in `/tmp`. Static reasoning only.

## Workflow

1. Identify the target file(s): the one the user names, else the most recently modified `*.cpp` in the workspace root.
2. Read the full file.
3. Infer constraints from the code itself (input sizes, loop bounds, value ranges, array sizes) and state them as `[INFERENCE]` when the statement isn't available.
4. Work through all three checklists below.
5. Report in the output format. Every finding cites exact line numbers and quotes the relevant code.

## Checklist A — implementation precision

How precisely the code implements a correct algorithm:

- **Correctness of the algorithm** for the inferred task: does the logic actually solve it, or only pass the visible samples?
- **Edge cases:** empty/minimal input, single element, all-equal, extremes at array bounds, `n = 1`, zero, negative values where the value domain allows.
- **Off-by-one:** loop bounds (`<` vs `<=`), prefix/suffix index arithmetic, binary-search mid computation and termination.
- **Integer overflow:** products of two input-scale values, sums over `n` terms, `a * b / c` order of operations. Check declared types against inferred ranges (`int` vs `long long`).
- **Floating point:** equality comparisons, precision loss, avoidable division.
- **Undefined behavior:** uninitialized variables, out-of-bounds indexing, signed shift/overflow, reading past EOF (`cin` without success checks when input count is uncertain), `size_t` underflow in reverse loops.
- **Input parsing:** read order matches the inferred input format; unused reads or missed reads; `getline`/`cin` mixing.
- **State hygiene:** stale globals across multiple test cases (CodeChef is multi-test by default — flag any global not reset per test case), shadowed variables, copy-paste divergence in repeated blocks.
- **Termination:** every loop provably advances; `while` loops with float or divider-based conditions can't spin.

## Checklist B — speedup opportunities

Ordered by impact. Only report what the code actually pays for; cite the line.

- **Algorithmic:** worse-than-needed complexity (e.g. $O(n^2)$ where sorting + two pointers gives $O(n \log n)$, or re-computing a value inside a loop that is loop-invariant). State the current vs achievable complexity.
- **I/O:** `endl` (flushes) instead of `'\n'`; missing `ios_base::sync_with_stdio(false)` / `cin.tie(nullptr)`; per-element `printf` where a buffered write or `puts`-style batch works.
- **Allocation:** per-iteration `vector` construction, `string` concatenation in loops, passing containers **by value** where `const&` suffices, missing `reserve`, `map` where `unordered_map` (or sorting + array) suffices, `set` used only for membership on a small value domain where a `vector<bool>`/bitmask works.
- **Redundant work:** recomputed subexpressions, modulo on values that fit (skip `%` when a subtraction works), repeated function calls with identical arguments in a loop condition, deep recursion where iteration avoids call overhead.
- **Constant factor:** `memset` of unused regions, sorting when only max/min is needed, `pow()` for integer exponents, `long double` where `double` suffices (or `long long` where no floats needed).
- Only suggest changes that preserve the algorithm's correctness contract; note the estimated effect (e.g. "likely 2–3× on this loop") and mark pure-style items as such — do not inflate micro-nits into speed claims.

## Checklist C — simplification

Could the same solution be written in fewer, cleaner lines that would be easier to debug under contest pressure? Only flag material wins, not style nits:

- **Copy-paste blocks:** repeated near-identical branches or read/print blocks that collapse into a loop, a helper function, or a table lookup.
- **STL one-liners:** hand-rolled loops replaceable by `accumulate`, `max_element`/`min_element`, `count`, `sort` + `unique`, `minmax`, `lower_bound`, `__builtin_popcount`.
- **Branch structure:** nested if/else chains reducible to a direct formula or single expression; flag variables where early `return` flattens nesting; duplicated condition tests.
- **Boilerplate:** per-test-case setup that belongs outside the loop; unused includes/variables/macros; over-built templates doing one job.
- **Debuggability check:** a construct that is short but hard to debug (one-letter variable soup, deep ternary nesting, macro trickery) is NOT a simplification — flag it as a risk under Checklist A instead. The goal is fewer lines *and* easier debugging, not golf.
- Every suggestion must preserve behavior and complexity exactly. Present the rewrite as a short sketch in the reply (never an edit) and state the estimated line delta (e.g. "12 → 5 lines").

## Output format

```
## Review: <file>
Algorithm: <one line — what it does, inferred complexity, [INFERENCE] tag where guessed>

### Precision
- <line N>: <finding>            (severity: blocker | risk | nit)

### Speedups
- <line N>: <change> — <why, estimated impact>   (kind: algorithmic | io | allocation | constant)

### Simplifications
- <lines N–M>: <what collapses into what> — <why easier to debug>   (kind: dedup | stl | restructure)

### Verdict
<Correct as written? If not, what breaks. If yes: is it the straightforward implementation or does it leave measurable speed on the table?>
```

If the file is fully correct with no material speedups or simplifications, say so plainly — do not manufacture findings.