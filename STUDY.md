# Study guide

A step-by-step path through this project, for people who are new to proofs. You don't need to know Rust or maths beyond school level. Every AnTT example and answer on this page was checked with AnTT.

First set up AnTT as the [README](README.md#try-it) describes, and check that `./check.sh` prints two lines that start with `OK`. To check your own edits and see the full messages, run this from the `proof` folder:

```sh
../../rattle/antt/target/release/antt check src
```

## 1. The big idea

A **test** tries some inputs. A **proof** covers all of them.

Our guard takes three 32-bit numbers. That is about 79 octillion combinations (79 followed by 27 zeros), so no test can try them all. A proof shows that the rule holds for each one, in under two seconds.

There are always three parts:

| Part | Question it answers | In this project |
|---|---|---|
| Code | What does the program do? | [`guard/src/lib.rt`](guard/src/lib.rt) |
| Specification | What should it do? | [`guard/specs/Lib.antt`](guard/specs/Lib.antt), and the `requires` and `ensures` lines in the code |
| Proof | Why do the two agree? | [`proof/src/Lib.antt`](proof/src/Lib.antt) |

The checker makes sure that the proof is right. **You** still have to make sure that the specification says what you want.

## 2. Words to know

| Word | Meaning |
|---|---|
| Rattle | The programming language. It looks like Rust. |
| AnTT | The proof assistant inside Rattle. It checks the proofs. |
| Contract | The promises of a function: its `requires` and `ensures` |
| `requires` | What must be true before the function is called |
| `ensures` | What is true when the function returns |
| `#[total]` | The function always finishes and never panics |
| Invariant | A fact that stays true each time round a loop |
| Overflow | A result that is too big for its type. A `u32` holds at most 4,294,967,295. |
| Counterexample | Inputs that show that a claim is false |

## 3. Symbols to know

| Symbol | Read it as |
|---|---|
| `ℕ` | A whole number from 0 up, of any size |
| `a ≡ b` | `a` equals `b` |
| `a ≤ b` | `a` is at most `b`, as a claim to prove |
| `leb a b` | "Is `a` at most `b`?", as a `true` or `false` that code can use |
| `→` | "gives" between types, or "implies" between claims |
| `[]` | The empty list |
| `x ∷ rest` | A list with `x` first, then `rest` |
| `cond c a b` | If `c` then `a`, else `b` |

AnTT calls functions without brackets or commas: `leb a b`, not `leb(a, b)`. Put spaces around every symbol.

## 4. Your first proofs

In AnTT, a claim is written like a type, and its proof is a value below it. Add these to the end of `proof/src/Lib.antt`, then check the file:

```antt
two_and_two : 2 + 2 ≡ 4
two_and_two = refl

order_does_not_matter : (a b : ℕ) → a + b ≡ b + a
order_does_not_matter a b = omega
```

- `refl` means "work out both sides, and they are the same".
- `omega` is a tactic: it searches for a proof about whole numbers for you.

Now change the `4` to a `5`. AnTT refuses, and the last part of its message says that it expected `Path ℕ 4 5` but found `Path ℕ 4 4`. In other words, you claimed that 4 is 5. Change it back before you go on.

## 5. Read the real proof

Open [`proof/src/Lib.antt`](proof/src/Lib.antt) and read it in this order:

1. **`spend`** is the specification. Pay a request if it fits, and skip it otherwise.
2. **`approve`** is the check that the code makes. It subtracts, so nothing can overflow.
3. **`approve_is_right`** says that this check gives the same answer as adding with unlimited numbers. `grind` is a stronger tactic than `omega`, and it finds the proof by itself.
4. **`never_over_budget`** is the main result. Look at how it handles a list:
   - An empty list pays nothing more, so the total stays within the budget.
   - For `amount ∷ rest`, the proof uses itself on the shorter list `rest`.

5. **`always_within_budget`** covers a budget that changes. An `Event` is a payment or a change of the limit, and the proof handles a list of them one at a time. It works because `new_limit` never goes below what is already spent.

This way of proving things about lists is called **induction**. It is like a row of dominoes: show that the first one falls, and that each one knocks over the next.

Then open [`proof/refused/src/Lib.antt`](proof/refused/src/Lib.antt). It claims that the buggy check is right, and AnTT answers with a counterexample.

## 6. Compare it with the Rattle code

Open [`guard/src/lib.rt`](guard/src/lib.rt). The function `run` uses a loop where the proof used a list. A proof about a loop needs an invariant, which is in [`guard/proofs/Invariants.antt`](guard/proofs/Invariants.antt). It says two things that are true before and after every request:

- We haven't spent more than the limit.
- Finishing the rest of the list from here gives the total that the specification asks for.

These two files haven't been checked by the full Rattle compiler yet. The README says [what has been checked](README.md#what-has-been-checked-and-what-hasnt).

## 7. Exercises

Try each one before you open its answer.

**1. Break it.** In `proof/src/Lib.antt`, change `limit - spent` to `limit` in `approve`. What does AnTT say?

<details>
<summary>Answer</summary>

It refuses `approve_is_right`, and shows that the claim fails when `limit`, `spent` and `amount` are all 1. The budget is used up, but the broken check pays again. It also refuses the theorems that depend on it, such as `never_over_budget`. Undo the change afterwards.

</details>

**2. Prove that the total never goes down.** The claim is `spent ≤ run limit spent requests`. Copy the shape of `never_over_budget`.

<details>
<summary>Answer</summary>

```antt
pub never_goes_down : (limit spent : ℕ) (requests : List ℕ) → spent ≤ run limit spent requests
never_goes_down _ _ [] = omega
never_goes_down limit spent (amount ∷ rest) =
    grind_qf (never_goes_down limit (spent + amount) rest, never_goes_down limit spent rest)
```

`grind_qf` is another tactic. The brackets give it two facts to use: the same claim for the rest of the list, if we paid and if we didn't.

</details>

**3. Add a cap on each payment.** Write a check that also refuses any single payment over `cap`. Prove that a payment that it approves is never over the cap.

<details>
<summary>Answer</summary>

First add `◌&&◌` ("and") to the names on the `from std.Bool use ..` line at the top of the file. Then add this at the end:

```antt
abbrev pub approve_capped : (cap limit spent amount : ℕ) → Bool
approve_capped cap limit spent amount = leb amount cap && approve limit spent amount

pub never_over_cap : (cap limit spent amount : ℕ)
    → approve_capped cap limit spent amount ≡ true → amount ≤ cap
never_over_cap cap limit spent amount said_yes = grind_qf
```

</details>

## 8. Check yourself

<details>
<summary>Can a proved program still do the wrong thing?</summary>

Yes. The proof only shows that the code matches the specification. If the specification is wrong or leaves something out, the program can be proved and still not do what you want. Rattle itself is also a research preview with known holes.

</details>

<details>
<summary>Why does <code>amount &lt;= limit - spent</code> not have an overflow problem of its own?</summary>

Subtraction goes wrong only when `spent` is larger than `limit`. The line `requires { spent ≤ limit }` rules that out, and the caller has to prove it. That includes whoever changes the limit, which is why `set_limit` exists.

</details>

<details>
<summary>What is the difference between <code>a ≤ b</code> and <code>leb a b</code>?</summary>

`a ≤ b` is a claim that you prove. `leb a b` is a value, `true` or `false`, that a program can compute and act on.

</details>

<details>
<summary>Is the budget safe if two agents ask at the same moment?</summary>

This proof doesn't say so. It handles one request at a time. If both agents read the same `spent` before either one writes it back, both can be paid from the same money. You would need a lock or a transaction, and a proof about that too.

</details>

## 9. Where to go next

1. Read [A guide to Rattle](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md), as far as the section on proofs.
2. Read the start of [the AnTT primer](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md).
3. Look through Rattle's [first programs](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs), and pick one to change.
4. Write a guard of your own, such as a limit on how many emails an agent may send.

The [README](README.md#learning-links) has more links, including Rust, Lean, Verus and Dafny.
