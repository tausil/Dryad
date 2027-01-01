# Ideas for 2027

Thesis titles, special problems and builds that came out of the papers. This list grows as papers are added.

**How to read the evidence**
- **Read:** the whole paper was read and has a note here.
- **Part:** only the quoted section was read so far.
- **Abstract:** only the abstract was read. Read the paper before citing it.

Status is `idea`, `chosen`, `building` or `done`. A "gap" means a paper says it is open, or that a quick search on 1 January 2027 did not find it. It is not proof that nobody has done it, so do a proper literature search before proposing one.

| # | Title | Type | Field | Status |
|---|---|---|---|---|
| 1 | Ask Now or Ask Later? | Thesis | AI and people | `idea` |
| 2 | Undoing Insecure Code | Thesis | AI and security | `idea` |
| 3 | When the Warning Is Old | Thesis | AR and safety | `idea` |
| 4 | The Missing Explanation | Special problem | AI agents | `idea` |
| 5 | Undo journal | Weekend build | AI agents | `idea` |
| 6 | One in a Hundred | Special problem | Security testing | `idea` |

**Suggested order:** build 5 first, because it is small and becomes the base for 1 and 4. Then choose between 1 and 2 for a thesis. Idea 6 is the smallest research option in security, and its test set could be reused for 2.

## 1. Ask Now or Ask Later?

**Full title:** *Ask Now or Ask Later? Effects of Clarification Timing on Selective Undo in AI-Assisted Spreadsheets*

- **Question:** is it better for an agent to ask what you meant when you approve an edit, or later when you undo something?
- **Why it matters:** asking early interrupts everyone. Asking late relies on people remembering what they meant.
- **Backed by:**
  - [What Must an Agent Remember to Undo Its Work?](papers/agent-undo.md) (Read). Its replies were simulated, and it calls for a study with human collaborators (p. 7).
  - [Is That Clear?](https://arxiv.org/abs/2611.01087) (Abstract). With 180 people, clarifying questions raised satisfaction, but people then checked answers less and accepted more wrong ones.
  - [Pista](https://arxiv.org/abs/2604.20070) (Abstract). A spreadsheet agent that lets users branch from any step, tested with 16 people.
- **Method:** build a small spreadsheet tool with both versions. Each participant uses both, in mixed order.
- **Measure:** correct repairs, wrong repairs accepted, time taken, and number of interruptions.
- **Smallest version:** one sheet, six scripted tasks, a pilot with 5 people.
- **Biggest risk:** recruiting enough people, and getting ethics approval in time.

## 2. Undoing Insecure Code

**Full title:** *Undoing Insecure Code: Selective Repair of Security API Misuse in AI-Assisted Development*

- **Question:** when an AI agent's early security mistake is withdrawn, can its later work be kept without bringing the mistake back?
- **Why it matters:** one bad choice, such as a weak encryption setting, can spread into the code written after it.
- **Backed by:**
  - [Detecting Misuse of Security APIs](papers/security-api-misuse.md) (Read). Only 4 of 69 reviewed studies generate a fix suited to the program (p. 21), and weak support for repair is listed as an open issue (p. 32). It also calls language models under-explored here (p. 30). Its search ended in November 2022 (p. 5), so newer work must be checked.
  - [An Investigation into Misuse of Java Security APIs](https://arxiv.org/abs/2404.03823) (Abstract). About 70% of ChatGPT's code samples for 48 tasks misused a security API.
  - [CIPHER](https://arxiv.org/abs/2602.01438) (Abstract). Asking for secure code reduced some problems but did not reliably remove them.
  - [What Must an Agent Remember to Undo Its Work?](papers/agent-undo.md) (Read). Supplies the replay method. Undo across several edits was tested only on workbooks. Its Python and SQL tests carried a single operation over to new data (pp. 5-6).
- **Method:** create short coding histories with one planted misuse. Compare three repairs: ask the model to fix it, restore the old version, and replay the later edits.
- **Measure:** misuse removed, tests still passing, and later work kept.
- **Smallest version:** Python only, one library, three kinds of misuse, 20 histories.
- **Biggest risk:** code edits are harder to replay than spreadsheet edits, so the scope must stay narrow.

## 3. When the Warning Is Old

**Full title:** *When the Warning Is Old: Showing Data Freshness in Augmented Reality Pedestrian Alerts*

- **Question:** do people make safer choices when an AR warning shows how old its information is?
- **Why it matters:** if a warning simply disappears, someone could take that to mean the road is clear.
- **Backed by:**
  - [A Field-Validated Framework Integrating Digital Twins and AR](papers/ar-blind-spot.md) (Read). Its glasses remove a cue after 0.5 s without fresh data (p. 7). It warns that an empty display could suggest a clear road (p. 3) and leaves testing how pedestrians respond to future work (p. 12).
  - [Wearable AR System for Real-Time Pedestrian Conflict Alerts](https://doi.org/10.3390/electronics14010099) (Abstract). Tests accuracy and delay; its abstract mentions no study of how people respond.
  - [Differences in drivers' dependence on AR warning information](https://doi.org/10.3389/frvir.2025.1638823) (Abstract). Novice drivers relied more on AR cues in easier daytime conditions. These were drivers, not pedestrians.
- **Method:** a simulated crossing on a screen or headset, never a real road. Compare a normal warning, one that fades with age, and one that says "no data".
- **Measure:** unsafe crossing choices, reaction time and trust.
- **Smallest version:** a desktop 3D scene with one intersection.
- **Biggest risk:** a simulation may not reflect how people behave on a real street.

## 4. The Missing Explanation

**Full title:** *The Missing Explanation: Detecting False Agreement in Selective Undo for AI Agents*

- **Question:** can an agent notice that the true meaning of an edit is not on its list?
- **Why it matters:** this is the method's most serious failure. All the replays agree, and all are wrong.
- **Backed by:**
  - [What Must an Agent Remember to Undo Its Work?](papers/agent-undo.md) (Read). On 16 histories written without knowledge of its operation list, the built-in version made 8 wrong repairs and 1 exact one (p. 13, Table A.8).
- **Method:** remove operations on purpose, then test warning signs, such as candidates proposed by a second source that disagree.
- **Measure:** wrong repairs caught against correct repairs needlessly blocked.
- **Smallest version:** idea 5 plus 50 generated histories. No human participants needed.
- **Biggest risk:** so far it rests on one paper, so it needs more reading first.

## 5. Undo journal for a tiny price list

- **What:** a small program that edits a table, remembers every operation that could explain each edit, and undoes one old edit without losing the later ones.
- **Backed by:** [What Must an Agent Remember to Undo Its Work?](papers/agent-undo.md) (Read). The note has a working starting point in Python.
- **You would learn:** program state, replaying history, testing, and when software should ask instead of guess.
- **Size:** a weekend.
- **Smallest version:** one table, four operations, one undo command, no AI.
- **Biggest risk:** if the true operation is not on the list, it can be confidently wrong. That failure is what idea 4 studies.

## 6. One in a Hundred

**Full title:** *One in a Hundred: Evaluating Security API Misuse Detectors on Realistic Mixes of Code*

- **Question:** how much does a misuse detector's precision fall when misuses are as rare as they are in real code?
- **Why it matters:** a tool can look accurate on a test set full of mistakes, then bury a developer in false alarms.
- **Backed by:**
  - [Detecting Misuse of Security APIs](papers/security-api-misuse.md) (Read). None of the reviewed studies explicitly considered an unrealistic mix of good and bad cases, or training on future data (p. 31). Three of the five benchmarks made for this problem are synthetic (p. 30).
- **Method:** run two or three open-source detectors on test sets with 40%, 10% and 1% misuse, then compare the measured precision with the formula in the note.
- **Measure:** recall, precision, false positive rate, and false alarms per thousand calls.
- **You would learn:** static analysis, fair testing, and basic statistics for security tools.
- **Size:** a few weeks. No human participants needed.
- **Smallest version:** Python only, one detector, three kinds of misuse, 200 labelled calls.
- **Biggest risk:** the real share of misused calls is unknown, and labelling code correctly takes time. It also rests on one review, so read newer detector papers first.
