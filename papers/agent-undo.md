# What Must an Agent Remember to Undo Its Work?

## Details

| Item | Value |
|---|---|
| Title | What Must an Agent Remember to Undo Its Work? |
| Authors | Tianyi Huang, Christopher Gao, Suri Li, Derek Li, Jason Li |
| Year | 2026 |
| Link | [arXiv 2612.48887](https://arxiv.org/abs/2612.48887) |
| Version read | v1, 30 December 2026, all 19 pages |
| Peer review | Not stated; read as a preprint |
| Topic | AI agents, memory, selective undo |
| Status | `reading` |
| Licence | CC BY-SA 4.0 for the paper (shown on its arXiv page) and for this note |

This is a study note, not the paper. The figures are drawn for this note. Page numbers refer to the arXiv PDF.

## In one minute

**Problem.** You ask an AI agent for several edits, then want to take back an early one and keep the rest. The later edits must be replayed on a different starting point. But one visible change can have several explanations, and they can give different results when replayed.

**Idea.** For each edit, the agent keeps every operation that fits what happened, not just its best guess. To undo, it replays all the combinations. If they all end in the same workbook, it commits. If not, it holds back or asks.

**Result.** On 32 unseen test histories, this rule made 19 exact repairs. Demanding one certain explanation per edit made only 5 (p. 3, Table 1). Neither rule made a wrong repair in that test (p. 3, Table 1; p. 10, Table A.1, "Add request candidates" rows).

**The lesson.** You do not need to know exactly what someone meant. You need to know whether the difference still matters.

## Background

- **Agent:** a program that uses a language model to take actions, such as editing a spreadsheet.
- **Workbook:** a spreadsheet file, with its rows, columns and values.
- **Formula:** a cell instruction that calculates a value from other cells, so it updates when they change.
- **State:** everything in the workbook at one moment. The paper writes the states as $s_0, \dots, s_T$.
- **Operation:** an action that turns one state into the next, such as "add 6" or "set to 66".
- **Ordinary undo:** go back to an old version and lose everything after it.
- **Selective undo:** remove one earlier edit and keep the later ones by replaying them.
- **Replay:** run a later edit again, this time on a different starting state.
- **Deterministic:** the same input always gives the same output. The method assumes this.
- **Undefined, written** $\bot$**:** the operation cannot run, for example copying a row that no longer exists.
- **Candidate:** an operation that could explain an edit. Keeping all the candidates that fit the examples is an older idea from programming by demonstration (p. 1).
- **Sign-off:** the moment a person confirms an edit. It is the best time to ask, because they still remember what they meant.
- **Development and held-out sets:** you tune a method on the first and test it on the second.
- **Defer:** decline to give an automatic repair.

## How it works

### The trap: one edit, several meanings

This is my own example, in the spirit of the paper's room-capacity one (p. 1). A café drink costs 50. Edit 1 raises it to 60. Edit 2 changes it to 66. Three operations explain edit 2 equally well:

| Candidate | On 60 | On 50, after undoing edit 1 |
|---|---|---|
| Set to 66 | 66 | 66 |
| Add 6 | 66 | 56 |
| Raise by 10% | 66 | 55 |

![Three meanings explain the same edit, but undoing edit 1 pulls them apart.](figures/agent-undo/ambiguity.png)

Looking harder at the finished sheet cannot help. The missing fact was never written down.

### Step 1: Keep a journal

For each edit the agent stores the request, the operations that fit, and the examples they were checked against. Formally (p. 2, Eq. 3):

$$C_t = \{ f \in F_t \mid f(x) \simeq y \text{ for every } (x,y) \in D_t \}$$

In words: from all proposed operations $F_t$, keep each one that gives the right output on every known example in $D_t$.

**Isn't** $\simeq$ **just "equals"?** Almost. The paper uses it for equality of *observable results* (p. 2). "Set to 66" and "add 6" are different operations, so they are not equal as operations. Run on 60, their results are the same, which is what $\simeq$ compares. An undefined result matches only another undefined result. The final comparison also treats the whole number 5 and the decimal 5.0 as the same (p. 3).

### Step 2: Ask a useful question

Ask about an imaginary input where the candidates disagree: "If the drink cost 80, what would you enter?" The answers would be 66, 86 or 88, so one reply settles it.

To choose the input $z$, the paper maximizes this score (p. 2, Eq. 4):

$$|M_t|^2 - \sum_v n_v(z)^2$$

Here $|M_t|$ is the number of candidates on the menu, and $n_v(z)$ is how many of them predict answer $v$. A higher score means the input separates more pairs.

- Ask about 60: all three say 66, so the score is $9 - 3^2 = 0$. Useless.
- Ask about 80: three different answers, so the score is $9 - (1+1+1) = 6$. Best possible here.

The agent skips the question if no answer could change the outcome of undoing any earlier edit (p. 2, Eq. 5).

### Step 3: Replay every possibility

To undo edit $j$, start from the state just before it. Then apply every candidate of each later edit to every state reached so far (p. 2, Eq. 6):

$$W_t = \{ f(w) \mid w \in W_{t-1},\ f \in C_t \}, \qquad t > j$$

Paths that reach the same state are merged, which keeps the work down. The system gives up if a step passes 2,048 different states (p. 3).

### Step 4: Commit only on agreement

- **One defined result left:** commit it.
- **Several results, or some path is undefined:** defer, or ask.

Agreement can arrive late. If edit 3 sets the price to 70, all three paths end at 70 and the doubt about edit 2 no longer matters.

![Undoing edit 1 gives three possible prices. A later fixed price makes them agree again.](figures/agent-undo/replay.png)

![The full loop, from recording an edit to committing or asking.](figures/agent-undo/loop.png)

### Try it in code

This toy version, written for this note, covers steps 1, 3 and 4:

```python
ops = {
    "set to 66": lambda p: 66,
    "add 6": lambda p: p + 6,
    "raise 10%": lambda p: round(p * 1.1, 2),
}

def fits(ops, examples):
    return {name: f for name, f in ops.items()
            if all(f(x) == y for x, y in examples)}

def undo(start, later_edits):
    states = {start}
    for candidates in later_edits:
        states = {f(s) for s in states
                  for f in candidates.values()}
    if len(states) == 1:
        return states.pop()
    return f"ask: {sorted(states)}"

edit2 = fits(ops, [(60, 66)])
print(undo(50, [edit2]))         # ask: [55.0, 56, 66]

edit3 = {"set to 70": lambda p: 70}
print(undo(50, [edit2, edit3]))  # 70

edit2 = fits(ops, [(60, 66), (80, 86)])
print(undo(50, [edit2]))         # 56
```

## Results

### Main test: undo in multi-edit histories

Each of the 32 held-out histories has one withdrawal. Of these, 26 have a single correct answer, 2 are ambiguous and 4 make a required operation undefined (p. 3). So 26 is the most any automatic rule can get right, because the paper counts any automatic commitment on the other six as wrong (p. 9).

| What must agree | Exact, of 32 |
|---|---|
| One operation at each edit | 5 |
| One workbook after each edit | 18 |
| One final workbook | 19 |
| Final workbook, plus limits from the request's wording | 21 |

Source: p. 3, Table 1.

- **Most of the gain is simple.** 13 of the 14 extra repairs came from different operations giving the same workbook right after an edit. Only one needed to wait until the end of the history (p. 4).
- **The gain is large but uncertain.** It is 43.8 percentage points, with a 95% interval of 25.0 to 62.5 (p. 4).
- **Questions help.** Before any reply, 6 of the 26 answerable cases had one possible outcome. After 62 simulated replies, 13 more did (p. 4).
- **Clever timing barely helped.** Across 66 withdrawals, the policy for when to ask recovered 37 workbooks. Spreading the same number of questions evenly would be expected to recover 37.1 (p. 4).

### When is one predicted repair enough?

Instead of demanding full agreement, an agent could pick its best guess and commit when enough candidate paths support it. The authors tested this on 96 withdrawals from an earlier set of histories, using cut-offs tuned on separate data (p. 4, Table 3). These are the results when the operation was saved at sign-off:

| Commit when | Exact | Wrong |
|---|---|---|
| Few operations fit each edit | 69 | 6 |
| Two-thirds support each next step | 70 | 1 |
| Two-thirds support the final workbook | 71 | 1 |
| All paths support the final workbook | 70 | 0 |

Accepting less than full support gained one exact repair and one wrong one. Full support is the same as final agreement (p. 4).

### When a real model does the edits

GPT-5.4 mini carried out every edit correctly in 24 of the 32 held-out histories. The chart shows what happened when one edit was then undone in those 24 (p. 4, Table 2).

![Outcomes on the 24 test histories where every original edit by the model was correct (data: p. 4, Table 2).](figures/agent-undo/results.png)

Replaying the exact commands the model ran gave 5 wrong repairs, even though every original edit was right. **Doing the work correctly is not the same as remembering enough to undo it.** Counting all 32 histories, 15 had both correct edits and an exact automatic repair (p. 4).

### New histories from other sessions

The authors then used 32 new histories with 110 edits, written by model sessions that could not see the system. Other sessions proposed the candidate programs (p. 5; p. 13, Table A.9).

- Final agreement repaired 18 of the 19 cases with one correct answer, and deferred the other 14.
- The missed case needed "Fri", but both sets of programs wrote "Friday". The right answer was never a candidate.
- Running the first sequence that worked also got those 18, but committed in seven cases where the possible results differed. In four of those, the request needed clarification.

### Formulas hidden behind values

A cell can show 8 because someone typed 8 or because a formula computes 8. On 920 spreadsheet transfers, recording cell *contents* gave 578 exact and 92 wrong results. Recording only changes in displayed *values* gave 541 exact and 109 wrong (p. 5, Table 4).

### One more example goes a long way

- **Arithmetic problems:** 841 of 1,000 were right on every variation with no extra example, 932 after a simulated yes/no reply and 984 after a numerical reply (p. 6).
- **Database questions:** asking about 210 selected requests fixed 68 more outputs, against 8.8 expected from spreading the same number evenly. Asking 2,306 fixed 97 (p. 6).
- **Wrong replies hurt.** With 10% of yes/no replies flipped, asking 210 questions still helped (+40.6 outputs), but asking 1,043 left the total slightly below where it started (p. 19).

### Does the person want it to update?

Knowing the right formula is not enough. A report might need to stay live or stay frozen at the approved number. Asking models *what should happen if the source changes* raised the number of report pairs handled correctly from 14 to 34 of 48 for GPT-5.4 mini, and from 3 to 21 for nano. When the request left the choice open, mini asked for clarification once in 48 cases and nano never did (p. 6).

### Cost

Storing the candidate menus took a median of 1,363 extra bytes per history. Recovery took a median of 0.073 ms with stored menus and 9.96 ms when rebuilding them (p. 11).

## How far to trust it

**What the authors admit (p. 7)**
- The multi-edit histories are synthetic and the human replies are simulated.
- Operations are deterministic and outside inputs are fixed. Simultaneous edits and actions that cannot be reversed are not covered.
- Agreement only covers the possibilities in the journal. If the true meaning is missing, the agent can agree on a wrong answer.

**What I would add (my take)**
- **The missing-candidate risk is serious.** On 16 histories written without knowledge of the system's operation list, the built-in version made 1 exact repair and 8 wrong ones (p. 13, Table A.8). Programs proposed by a language model did far better, with 14 exact and 0 or 1 wrong. "Zero wrong" in the main test depends on having the right candidates.
- **A short list can hide the answer.** With at most 18 candidates per edit, the system missed one of the 26 correct answers and made 1 wrong repair. Lifting the limit alone did not help. Adding candidates from the request's wording did, giving 0 wrong (pp. 9-10, Table A.1).
- **The main test is small.** It has 32 histories from 16 families, which is why the interval is so wide.
- **The 21 is weaker evidence than the 19.** The wording checks were frozen before rescoring, but overall results and some worked examples from those 32 histories were already known (p. 9).
- **The spreadsheet test was not fully fresh.** Earlier policies had already been scored on the same instructions (p. 5).

**Verdict:** trust the core idea, which is clear and easy to check yourself. Treat the exact percentages as early evidence.

## Use it

**Weekend experiment: an undo journal for a tiny price list**
1. Start from the code above with one table of five items.
2. Support four operations: set, add, multiply and copy from another item.
3. Save each edit as the request, the value before, the value after and the surviving candidates.
4. Add an "undo edit N" command that commits on agreement and otherwise shows the possible results.
5. Write 10 short histories by hand, including two where the true operation is missing. Count exact, wrong and deferred.

You will have learned it when you can explain why a history with a missing operation goes wrong.

**Rules to borrow for any agent you build**
- Log the request and the operation, not only the result.
- Store formulas and links as well as the values they show.
- Ask while the person still remembers, using a concrete "what if".
- Record whether a value should stay live or stay fixed.
- When the possibilities disagree, show the difference instead of guessing.

More build ideas are in [ideas.md](../ideas.md).

## Connections

- **Related notes:** none yet, this is the first.
- **Possible concept page:** "knowing when not to answer", once a second paper uses it.
- **Read next, all cited by this paper (pp. 7-9):**
  - Lau et al. 2003, *Programming by Demonstration Using Version Space Algebra*: where keeping all the fitting programs comes from.
  - Myers et al. 2015, *Selective Undo Support for Painting Applications*: selective undo when the commands are already known.
  - El-Yaniv and Wiener 2010, *On the Foundations of Noise-free Selective Classification*: the theory of declining to predict.

## Quiz

Answer from memory first, then open the answer.

**Q1.** What is the difference between ordinary undo and selective undo?

<details><summary>Answer</summary>

Ordinary undo goes back to an old version and loses everything after it. Selective undo removes one edit and replays the later ones.

</details>

**Q2.** A cell goes from 20 to 30, then from 30 to 60. Name two operations that explain the second edit. What does each give if the first edit is undone?

<details><summary>Answer</summary>

"Add 30" gives 50, "double it" gives 40 and "set to 60" gives 60. Any two are correct.

</details>

**Q3.** For that second edit, why is "what would you enter if it held 30?" a useless question?

<details><summary>Answer</summary>

All the candidates give 60 on 30, so the reply rules nothing out. A good question uses an input where they disagree, such as 100.

</details>

**Q4.** The candidates for an edit disagree, yet the agent safely commits without asking. How?

<details><summary>Answer</summary>

Every replay still ends in the same final workbook, for example because a later edit sets the cell to a fixed value.

</details>

**Q5.** All the replays agree, but the repair is wrong. What happened?

<details><summary>Answer</summary>

The true operation was missing from the candidates, so the agreement was false. This is the method's main risk.

</details>

**Q6.** An agent saves the number 500 in a report, computed from a sales table. What two extra things should it record, and why?

<details><summary>Answer</summary>

The query or formula, so the number can be recomputed, and whether the person wants it live or frozen. Without the second, a correct formula can still produce the wrong repair.

</details>

## In my own words

<!-- Only the owner writes here. 2-3 sentences. -->
