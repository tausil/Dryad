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

### The running example

This example is mine, in the spirit of the paper's room-capacity one (p. 1). A café drink costs 50. Edit 1 raises it to 60. Edit 2 changes it to 66. Later, you ask the agent to undo edit 1 but keep edit 2. What should the price be?

It depends on what edit 2 *meant*. Three operations explain it equally well:

| Candidate | On 60 | On 50, after undoing edit 1 |
|---|---|---|
| Set to 66 | 66 | 66 |
| Add 6 | 66 | 56 |
| Raise by 10% | 66 | 55 |

![Three meanings explain the same edit, but undoing edit 1 pulls them apart.](figures/agent-undo/ambiguity.png)

Looking harder at the finished sheet cannot help. All three leave exactly the same sheet behind, so the missing fact was never written down.

### The symbols

| Symbol | Meaning | In the café example |
|---|---|---|
| $s_t$ | the state after edit $t$ | $s_0 = 50$, $s_1 = 60$, $s_2 = 66$ |
| $f_t$ | the operation behind edit $t$ | $f_2$ might be "add 6" |
| $j$ | the edit being undone | $j = 1$ |
| $H$ | the full history: states, requests, meanings | everything that happened |
| $r(H)$ | the record the agent actually kept | "60 became 66" |
| $C_t$ | operations that still fit edit $t$ | set, add, raise |
| $W_t$ | states reachable after replaying edit $t$ | 66, 56, 55 |

### What a correct undo is

Undoing edit $j$ means two things: go back to the state just before it, then run every later operation in order. As a formula (p. 2, Eq. 1):

$$R_j(H) = (f_T \circ \cdots \circ f_{j+1})(s_{j-1})$$

Read it from right to left. Start at $s_{j-1}$, the state before the unwanted edit. Apply $f_{j+1}$, the next edit, and continue until $f_T$, the last one. The small circle means "then feed the result into".

**By hand.** To undo edit 1, start at $s_0 = 50$ and apply $f_2$. If $f_2$ is "add 6", the answer is $50 + 6 = 56$. If it is "set to 66", the answer is 66. The formula is simple. The hard part is that we do not know $f_2$.

### When is undo possible at all?

This is the paper's main theoretical point (p. 2, Eq. 2). A record is good enough only if:

$$r(H) = r(H') \implies R_j(H) \simeq R_j(H') \quad \text{for every } j \in J$$

Here $J$ is the set of edits someone might want to undo. In words: **if two histories look the same in the record, undoing must give the same result in both.**

**Why this must be true.** Take two cafés:
1. In café A, edit 2 meant "add 6". The correct undo gives 56.
2. In café B, edit 2 meant "set to 66". The correct undo gives 66.
3. Both records say only "60 became 66".

The agent sees identical information in both cafés, so it has to behave the same way in both. Whatever it answers, it is wrong in at least one. Guessing at random does not help either: if both cafés are equally likely, it is right at most half the time (p. 2). A smarter model cannot fix this. Only a better record can.

**Isn't** $\simeq$ **just "equals"?** Almost. The paper uses it for equality of *observable results* (p. 2). "Set to 66" and "add 6" are different operations, so they are not equal as operations. Run on 60, their results are the same, and that is what $\simeq$ compares. An undefined result matches only another undefined result. The final comparison also treats the whole number 5 and the decimal 5.0 as the same (p. 3).

### Step 1: Keep a journal of what fits

For each edit the agent stores the request, the operations that could explain it, and the examples they were checked against. The ones it keeps are (p. 2, Eq. 3):

$$C_t = \{ f \in F_t \mid f(x) \simeq y \text{ for every } (x,y) \in D_t \}$$

- $F_t$ is every operation the agent can think of.
- $D_t$ is the list of known examples, each an input $x$ with its correct output $y$.
- The bar means "such that". An operation stays only if it is right on *every* example.

**By hand.** With one example, 60 becomes 66, all three operations pass. Add a second example, 80 becomes 86, and test again: "set to 66" gives 66 and fails, "raise by 10%" gives 88 and fails, "add 6" gives 86 and passes. One extra example left one meaning.

The proposals come from two places: a fixed list of operation types, and a language model that reads the request. The wording can reveal things the sheet cannot. "Cap this at 25" mentions 25 even when the cell already holds 23 and nothing visibly changes (p. 2).

### Step 2: Ask the most useful question

The agent can ask about an imaginary input: "If the drink had cost 80, what would you enter?" To choose the input $z$, it maximizes this score (p. 2, Eq. 4):

$$|M_t|^2 - \sum_v n_v(z)^2$$

$|M_t|$ is the number of candidates, and $n_v(z)$ is how many of them predict the answer $v$.

**Why squares?** They count pairs. With 3 candidates there are $3^2 = 9$ ordered pairs. A group of $n$ candidates that give the same answer contains $n^2$ pairs the question cannot separate. Subtract those and what remains is the number of pairs the question *can* separate.

| Question | Predicted answers | Score |
|---|---|---|
| "If it cost 60?" | 66, 66, 66 | $9 - 9 = 0$, useless |
| Two of three agree | for example A, A, B | $9 - (4 + 1) = 4$ |
| "If it cost 80?" | 66, 86, 88 | $9 - (1+1+1) = 6$, best |

**Is the question worth an interruption?** Even a question that separates the candidates may not matter. So the agent first checks what each possible answer $a$ would change (p. 2, Eq. 5):

$$S_j(a) = \{ f(w) \mid w \in S_j,\ f \in M_{t,a} \}$$

$S_j$ holds the states that could exist just before this edit if edit $j$ had been undone. $M_{t,a}$ holds the candidates that predict answer $a$. So $S_j(a)$ is where we could end up if the person answers $a$.

- **Edit 1 changed the price.** Undoing it gives $S_1 = \{50\}$. The three answers lead to 66, 56 or 55. They differ, so ask.
- **Edit 1 only renamed the drink.** Undoing it leaves the price at 60. Every answer leads to 66, so do not interrupt.

### Step 3: Replay every possibility

Start from the state before the unwanted edit, $W_j = \{s_{j-1}\}$. For each later edit, apply every surviving candidate to every state reached so far (p. 2, Eq. 6):

$$W_t = \{ f(w) \mid w \in W_{t-1},\ f \in C_t \}, \qquad t > j$$

**By hand,** adding an edit 3 that sets the price to 70:
1. Undo edit 1: $W_1 = \{50\}$.
2. Replay edit 2 three ways: $W_2 = \{66, 56, 55\}$.
3. Replay edit 3: $W_3 = \{70\}$.

![Undoing edit 1 gives three possible prices. A later fixed price makes them agree again.](figures/agent-undo/replay.png)

**Why use sets?** A set keeps one copy of equal states, so paths that meet are merged. Without merging, ten later edits with three candidates each would make $3^{10} = 59{,}049$ separate paths. With merging, each step costs at most the number of current states times the number of candidates (p. 2). As a safety limit, the system defers if a step goes past 2,048 different states (p. 3).

### Step 4: Commit only on agreement

- **One defined result left:** commit it.
- **Several results, or some path is undefined:** defer, or ask.

In the café, stopping after edit 2 leaves three results, so the agent must ask. After edit 3 there is one, so it can commit *without ever learning what edit 2 meant*. That is the central idea of the paper.

**Two ways this can go wrong (p. 3).** They pull in opposite directions:
- **Too few candidates:** if the true meaning is missing, the rest can agree on a wrong answer.
- **Too many candidates:** unlikely combinations that the person would never want can disagree and block a correct repair.

![The full loop, from recording an edit to committing or asking.](figures/agent-undo/loop.png)

### Why one answer is sometimes not enough

The paper gives a neat example with a meter bill (p. 11, Table A.5). The edits are:
1. Change the meter reading from 12 to 16.
2. Copy the reading to the bill, so the bill is 16.
3. Write 13 on the bill.
4. Add a standing charge of 2, so the final bill is 15.

Now undo edit 1, so the reading is 12 again. What did edit 3 mean?

- **"Set to 13":** the bill is 13, then 15 with the charge.
- **"Cap at 13":** the bill is 12, already under the cap, then 14 with the charge.

With no replies there are 17 possible outcomes. In the cap version, leaving out any one of the three replies still leaves at least three. Only all three together leave one. The value of a question depends on what else is already known.

### Try it in code

This toy version, written for this note, covers steps 1, 3 and 4:

```python
ops = {
    "set to 66": lambda p: 66,
    "add 6": lambda p: p + 6,
    "raise 10%": lambda p: round(p * 1.1, 2),
}

# Step 1: keep operations that match every example
def fits(ops, examples):
    return {name: f for name, f in ops.items()
            if all(f(x) == y for x, y in examples)}

def undo(start, later_edits):
    states = {start}
    # Step 3: every candidate on every state
    for candidates in later_edits:
        states = {f(s) for s in states
                  for f in candidates.values()}
    # Step 4: commit only on agreement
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

Throughout, **exact** means the repaired workbook matches the correct one completely, **wrong** means the system committed something else, and **deferred** means it declined to answer. For an undo tool, a wrong repair is worse than a deferral, because nobody is warned.

### Main test: undo in multi-edit histories

**What they did.** They built 32 held-out histories and undid one edit in each. Of these, 26 have a single correct answer, 2 are ambiguous and 4 make a required operation undefined (p. 3). Any automatic commitment on those last six counts as wrong (p. 9), so 26 is the best possible score. The rules below share the same candidates and replies. They differ only in *how much must agree* before committing.

**What they found** (p. 3, Table 1):

| What must agree | Exact, of 32 |
|---|---|
| One operation at each edit | 5 |
| One workbook after each edit | 18 |
| One final workbook | 19 |
| Final workbook, plus limits from the request's wording | 21 |

**Why each row improves on the one before:**
- **5 to 18: different meanings, same result.** In a garden register, "the largest plot", "plot H" and "every plot of area at least nine" all picked plot H after the undo (p. 4). The first rule refuses because three operations remain. The second sees one workbook and commits.
- **18 to 19: differences that disappear later.** A later edit overwrote the cell, like edit 3 in the café (p. 4).
- **19 to 21: using the words.** "Revise the Fan quote to forty" fits both "set to 40" and "at least 40". The wording points to setting a value, so the other reading is dropped (p. 4).

**What it means.** Most of the benefit comes from a simple change: compare *results*, not *explanations*.

**How sure is this?** The gain from 5 to 19 is 14 of 32, or 43.8 percentage points, with a 95% interval of 25.0 to 62.5 (p. 4). The interval comes from a *bootstrap*: imagine redrawing the 16 families of histories at random, with repeats allowed, work out the gain for each possible draw, and take the middle 95% (p. 11). It stays well above zero. It is wide probably because 16 families is a small number (my take).

### Did asking questions help?

**What they did.** They simulated a person who answers from the correct interpretation.

**What they found.** Before any reply, only 6 of the 26 answerable cases had one possible outcome. After 62 replies, 13 more did (p. 4). But choosing *when* to ask made little difference: the policy recovered 37 of 66 workbooks, and spreading the same number of questions evenly would be expected to recover 37.1 (p. 4).

**What it means.** Getting an example matters a great deal. In this test, clever timing did not.

### When is one predicted repair enough?

**What they did.** Instead of demanding full agreement, let the agent pick its best guess and commit when enough candidate paths support it. They tested this on 96 withdrawals from an earlier set of histories, using cut-offs tuned on separate data (p. 4, Table 3).

**What they found,** when the operation was saved at sign-off:

| Commit when | Exact, of 96 | Wrong, of 96 |
|---|---|---|
| Few operations fit each edit | 69 | 6 |
| Two-thirds support each next step | 70 | 1 |
| Two-thirds support the final workbook | 71 | 1 |
| All paths support the final workbook | 70 | 0 |

**What it means.** Relaxing full agreement to two-thirds gained one exact repair and cost one wrong one. Counting how many explanations fit, the first row, is a poor guide to whether the *result* is safe. Full support is the same rule as final agreement (p. 4).

### When a real model does the edits

**What they did.** So far the original edits were given. Here GPT-5.4 mini had to carry them out itself. It got every edit right in 24 of the 32 held-out histories. Then one edit was undone in those 24 (p. 4, Table 2).

![Outcomes on the 24 test histories where every original edit by the model was correct (data: p. 4, Table 2).](figures/agent-undo/results.png)

**What they found.** Replaying the exact commands the model had run gave 5 wrong repairs, even though every original edit was right. Requiring agreement gave none.

**What it means. Doing the work correctly is not the same as remembering enough to undo it.** The model's command was one valid explanation, but not always the intended one. Counting all 32 histories, 15 had both correct edits and an exact automatic repair (p. 4), so the full chain works a little under half the time.

### New histories from other sessions

**What they did.** To avoid testing on examples that suit the system, they used 32 new histories with 110 edits, written by model sessions that could not see it. Other sessions proposed the candidate programs (p. 5; p. 13, Table A.9).

**What they found.**
- Final agreement repaired 18 of the 19 cases with one correct answer, and deferred the other 14.
- The missed case needed "Fri", but both sets of programs wrote "Friday". The right answer was never a candidate.
- Running the first sequence that worked also got those 18, but committed in seven cases where the possible results differed. In four of those, the request needed clarification.

**What it means.** The idea holds on unfamiliar histories when a language model proposes the candidates. Its weak point is still a missing candidate.

### Formulas hidden behind values

**What they did.** A cell can show 8 because someone typed 8 or because a formula computes 8. If the order grows by 3 units at 16 each, the typed 8 stays 8 but the formula gives $8 + 48 = 56$ (p. 3, Figure 3). They compared two recorders on 920 spreadsheet transfers: one notices changes in displayed values, the other notices changes in cell contents.

**What they found** (p. 5, Table 4):

| What the recorder notices | Exact | Wrong | No output |
|---|---|---|---|
| Displayed values | 541 | 109 | 270 |
| Cell contents | 578 | 92 | 250 |

**What it means.** Recording contents gave 37 more exact results and 17 fewer wrong ones. An edit can change *how* a value is produced without changing the value, and a log of visible changes misses it completely.

### What one more example is worth

**Checking against a second workbook.** When a record learned from one workbook also worked on a second, it was exact on a third 87.4% of the time. When it failed the second, only 9.6% (p. 14, Figure B.1). A second example is a strong test of whether the meaning was understood.

**Arithmetic problems.** The system had to find the calculation behind an answer, then use it on changed numbers. With only the original answer, 841 of 1,000 problems were right on every change. One simulated yes/no reply raised that to 932, and a numerical reply to 984 (p. 6). A number can rule out more wrong formulas than a yes or no (my take).

**Database questions.** Asking about 210 carefully chosen requests fixed 68 more outputs, against 8.8 expected from spreading the same number evenly. Asking all 2,306 fixed only 97 (p. 6). Here, unlike in the main test, *which* questions to ask mattered a lot.

**When people answer wrongly.** With 10% of yes/no replies flipped, asking 210 questions still gained 40.6 outputs on average, but asking 1,043 ended slightly below the starting point (p. 19). Later questions are about cases that were probably right already, so a wrong reply does more harm than a right one does good (my take on why).

### Does the person want it to update?

**What they did.** The right formula can still give the wrong repair. A monthly report might need to stay *live* and follow its source, or stay *frozen* at the approved number. They tested whether models can tell which one a request asks for.

**What they found.** Asking models *what should happen if the source changes* raised the number of report pairs handled correctly from 14 to 34 of 48 for GPT-5.4 mini, and from 3 to 21 for nano. When the request left the choice open, mini asked for clarification once in 48 cases and nano never did (p. 6). A separate test with 512 requests measured the best case, where the system is given the *correct* choice of live or frozen. Exact repairs for mini rose from 268 to 473, and wrong ones fell from 181 to 0 (p. 19, Table E.1).

**What it means.** Permission is its own piece of information. It should be recorded, because these models rarely asked when it was missing (my take).

### Cost

Storing the candidate lists took a median of 1,363 extra uncompressed bytes per history. Recovery took a median of 0.073 ms with stored lists and 9.96 ms when rebuilding them (p. 11). At this size, cost is not a reason to skip the journal (my take).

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

- **Related note:** [Detecting Misuse of Security APIs](security-api-misuse.md). It describes insecure choices that later code can depend on, a possible new place to try selective undo (my idea, not a claim from either paper).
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
