# Learn Rattle: a spending guard for AI agents

A small first project in [Rattle](https://github.com/anthropics/rattle), Anthropic's new Rust-like language in which you prove that your code is correct.

**The idea:** an AI agent may ask to spend any amount of money. A few lines of ordinary code decide whether to pay. We prove that those lines never go over the budget, for every budget and every list of requests.

**New to proofs?** Start with the [study guide](STUDY.md). It explains the words and symbols, walks through the proof, and has exercises with answers.

## The bug

This is the check that most of us would write first:

```rust
fn approve(limit: u32, spent: u32, amount: u32) -> bool {
    spent + amount <= limit
}
```

It passes the obvious tests. But in a Rust release build, a 32-bit sum that gets too large wraps around to a small number:

```
limit 100, spent 0, agent asks for 40: PAID
limit 100, spent 40, agent asks for 20: PAID
limit 100, spent 60, agent asks for 70: refused
limit 100, spent 60, agent asks for 4294967290: PAID
```

The budget is 100, and the agent was paid more than 4 billion. (A Rust debug build panics here instead.) Try it with `rustc -O rust/naive.rs -o rust/naive && rust/naive`.

## The fix, with its promise

```rattle
#[total]
pub fn approve(limit: u32, spent: u32, amount: u32) -> bool
    requires { spent ≤ limit }
    ensures { result ≡ leb (spent + amount) limit }
{
    amount <= limit - spent
}
```

- `requires` is what the caller must prove first: we haven't overspent already.
- `ensures` is what the function promises: it says yes exactly when the payment fits. The `+` in a promise is ordinary maths, so it can't wrap around. (`leb a b` means "is `a` at most `b`?")
- `#[total]` says that it always finishes and never panics.

## What the proof checker says

Rattle's proofs are written in **AnTT**, the proof assistant that comes with it. `./check.sh` asks AnTT two things:

```
OK: the guard's proof checks. It never goes over budget.
OK: the buggy version is refused. AnTT's counterexample:
  ... `limit` = `1`, `spent` = `1`, `amount` = `4294967295` ...
```

The claim only describes how 32-bit addition works. AnTT found the numbers that break it by itself.

## What has been checked, and what hasn't

| Part | Status |
|---|---|
| [`proof/`](proof/src/Lib.antt): the guard's logic, written in AnTT | ✅ Proved: it matches its specification and never goes over budget |
| [`proof/refused/`](proof/refused/src/Lib.antt): the claim that the buggy version is right | ✅ Refused, with a counterexample |
| [`rust/`](rust/naive.rs): the bug in ordinary Rust | ✅ Runs, and overspends |
| [`guard/`](guard/src/lib.rt) and [`demo/`](demo/src/main.rt): the guard in Rattle | ✅ Compiles and runs with Rattle's small starter compiler, and pays out 60 of 100 as it should. ⏳ Its proofs haven't been run, since that needs the full compiler |

The proof in `proof/` is about a model of the guard, written by hand to match the Rattle code. The full Rattle compiler would prove the Rattle code itself. It has to be built from source, which its README says takes four to six hours on 12 cores with 32 GB of memory, so that is the next step.

Rattle is a research preview with known holes, and isn't meant for production. This project is for learning.

## Try it

You need x86-64 Linux (or WSL on Windows), Git, a C compiler and [rustup](https://rustup.rs). AnTT's README suggests 9 GB of memory. The build took about 20 minutes on 4 cores.

```sh
git clone https://github.com/AshokRana25/Learn-Rattle.git
git clone --depth 1 https://github.com/anthropics/rattle.git
(cd rattle/antt && cargo build --release -p antt)
cd Learn-Rattle && ./check.sh
```

The two folders have to be side by side.

To compile and run the Rattle code itself, without its proofs, use the small compiler that Rattle ships for bootstrapping. This took about 16 minutes on 4 cores:

```sh
export PATH=$PWD/../rattle/antt/target/release:$PATH
JOBS=3 ../rattle/rattle/reference/stage0/stage0.sh --unproved demo/crates ./demo.bin
./demo.bin; echo $?    # prints 60: the agent asked for 40, 20, 70 and 4294967290, and got 40 + 20
```

With the full compiler built, `bazel build //guard //demo` should prove the Rattle code, and `bazel build //broken/overflow` should fail. Those two commands have not been run yet.

## Where things are

| Folder | What is in it |
|---|---|
| `guard/` | The guard: code in `src/`, the promise in `specs/`, proofs in `proofs/` |
| `demo/` | A program that runs four requests through the guard |
| `broken/overflow/` | The buggy version in Rattle, which shouldn't build |
| `proof/` | The same logic in AnTT, which you can check without the compiler |
| `rust/` | The bug in ordinary Rust |

## Exercises

The [study guide](STUDY.md#7-exercises) has the answers.

1. Change `limit - spent` to `limit` in `approve` in `proof/src/Lib.antt`, and run `./check.sh`. What does AnTT say?
2. Prove that the total paid never goes down: `spent ≤ run limit spent requests`.
3. Add a limit for each single payment, and prove that no payment goes over it.

## Learning links

**Rattle**

- [The repository](https://github.com/anthropics/rattle)
- [A guide to Rattle](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md): start here
- [The language reference](https://github.com/anthropics/rattle/blob/main/rattle/docs/REFERENCE.md)
- [First programs](https://github.com/anthropics/rattle/tree/main/rattle/tests/first_programs): small examples without proofs, such as a bank and tic-tac-toe
- [Verified programs](https://github.com/anthropics/rattle/blob/main/rattle/tests/programs/README.md): small examples with proofs
- [A verified compiler](https://github.com/anthropics/rattle/blob/main/rattle/examples/exprc/README.md): a larger example
- [The threat model](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md): what a proof does and doesn't promise

**AnTT, for the proofs**

- [The primer](https://github.com/anthropics/rattle/blob/main/antt/docs/primer.md)
- [The skills for AI assistants](https://github.com/anthropics/rattle/tree/main/skills): give these to an AI model that helps you write Rattle

**Background**

- [The Rust book](https://doc.rust-lang.org/book/): Rattle's syntax and ownership follow Rust's
- [Learn Lean](https://lean-lang.org/learn): a more established proof assistant, with beginner material
- [The Verus guide](https://verus-lang.github.io/verus/guide): proofs about Rust code
- [Getting started with Dafny](https://dafny.org/dafny/OnlineTutorial/guide): a gentle introduction to `requires`, `ensures` and loop invariants

**News**

- [Help Net Security on Rattle's release](https://www.helpnetsecurity.com/2026/12/21/anthropic-rattle-language-available/)
- [The New Stack on Rattle](https://thenewstack.io/anthropic-rattle-verified-language/)
