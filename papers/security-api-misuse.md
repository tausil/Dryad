# Detecting Misuse of Security APIs: A Systematic Review

## Details

| Item | Value |
|---|---|
| Title | Detecting Misuse of Security APIs: A Systematic Review |
| Authors | Zahra Mousavi, Chadni Islam, Muhammad Ali Babar, Alsharif Abuadbba, Kristen Moore |
| Year | 2023, revised 2025 |
| Link | [arXiv 2306.08869](https://arxiv.org/abs/2306.08869) |
| Version read | v4, 14 May 2025, all 37 pages |
| Peer review | Marked "Manuscript submitted to ACM", for ACM Computing Surveys; acceptance is not stated in the PDF |
| Topic | Security, software engineering, program analysis |
| Status | `reading` |
| Licence | CC BY 4.0 for the paper (shown on its arXiv page), CC BY-SA 4.0 for this note |

This is a study note, not the paper. The figures and code are made for this note. Page numbers refer to the arXiv PDF. Labels such as S34 are the paper's own numbers for the studies it reviewed.

## In one minute

**Problem.** Developers usually call a ready-made security API for encryption or login instead of writing their own. The API can be excellent and the program still unsafe, because one wrong setting quietly switches the protection off.

**What the authors did.** They searched widely for studies on *finding* these mistakes, kept 69, and sorted them: which APIs, which mistakes, which detection methods, and how the methods were tested.

**Result.** They list 6 kinds of API and 30 kinds of misuse. Of the 69 studies, 66 compare code with rules or patterns, a few of them learned from code examples, and only 3 use machine learning (p. 21). Most look at cryptography and secure connections (pp. 6-7). Only 4 generate a fix suited to the program (p. 21).

**The lesson.** Security code can run perfectly and still protect nothing. Finding the mistake is well studied. Helping someone fix it is not.

## Background

### Words to know

- **API:** a set of ready-made functions that one program offers to another.
- **Security API:** an API whose job is protection, such as encryption or login.
- **Misuse:** calling an API in a way that breaks its rules for inputs, outputs or context (p. 3). The API itself is not broken.
- **Confidentiality:** only the right people can read the data.
- **Integrity:** nobody can change the data without being noticed.
- **Authentication:** proving who you are.
- **Authorization:** deciding what you may do.
- **Static detector:** a tool that looks for mistakes by reading code, without running it.
- **Systematic literature review:** a survey with a written, repeatable search plan, so that papers are not chosen by taste.

### Cryptography in six pieces

The paper groups low-level cryptography into six parts (pp. 7-8):

- **Symmetric encryption:** one shared key locks and unlocks. Data is usually cut into fixed-size *blocks*.
- **Asymmetric encryption:** a public key locks and a private key unlocks. Used the other way round, it makes a *digital signature* that anyone can check. *RSA* and *ECC* (elliptic-curve cryptography) are two families of this kind: RSA relies on how hard it is to split a huge number into its prime factors, and ECC on a hard problem about points on a curve. That explanation is general background; the paper names both only when it gives minimum key lengths and lists insecure ciphers (pp. 13-14).
- **Hash:** turns any input into a short fixed-length value. Changing the input a little changes the hash completely. A *message authentication code* (MAC) adds a secret key, so it also shows who sent the data.
- **Key derivation:** turns a password into a key. It mixes in a random *salt* and repeats the work many times (*iterations*) to slow down guessing.
- **Key storage:** a protected place for keys.
- **Random number generator:** makes unpredictable numbers from a starting value called a *seed*.

### Secure connections

**SSL** and its successor **TLS** protect data between an app and a server. The server shows a *certificate*, which is its identity card. The app must ask two separate questions (p. 8):

1. **Is the card genuine?** It must be signed by a trusted authority, through an unbroken chain, and not be expired or revoked.
2. **Is it the right person's card?** The name on it must match the server the app wanted.

## How it works

A review has two layers: how the authors did their search, and what the studies they found teach. This section covers both, in the paper's order.

### The running example

I will use a made-up café ordering app. It encrypts orders, talks to a server, and lets people log in with an account they already have. Every example about it is mine.

### Step 1: Find the studies

The search string has four groups of words, and a paper must match all four (p. 4, Table 1). Simplified, it is:

$$\text{security} \land \text{API} \land \text{misuse} \land \text{detection}$$

Read $\land$ as "and". Each word stands for a group joined by "or". For example, the misuse group is misuse, incorrect, insecure or vulnerabilit*, where the star accepts any ending.

**Why this shape?** "Or" inside a group catches authors who use different words. "And" between groups removes papers that only touch one part of the subject.

| Stage (p. 5, Figure 2a) | Papers |
|---|---|
| Found in three databases | 1,713 |
| After removing duplicates | 1,186 |
| After reading titles and abstracts | 68 |
| After reading the full text | 27 |
| Added by following citations | 42 |
| **Total** | **69** |

**Follow the numbers.** $27 + 42 = 69$. So 42 of 69, or 61%, came from following the references and citations of papers already found, a method called *snowballing*. My take: the search words alone missed most of the 69 studies, so copy the snowballing step if you do your own review.

The search ran in November 2022 (p. 5). To be kept, a paper had to be in English, peer-reviewed in a ranked venue, and at least six pages long (p. 5, Table 2).

### Step 2: Sort the APIs

| API | What it is for | Studies |
|---|---|---|
| Cryptography | encryption, hashes, keys | 43 |
| SSL and TLS | safe connections | 26 |
| OAuth | letting one app use your account on another without your password | 9 |
| Fingerprint | unlocking with a finger on Android | 1 |
| Spring Security | login and permissions in Java web apps | 1 |
| SafetyNet Attestation | checking that an Android phone or app was not tampered with | 1 |

These come from Table 3 (p. 7). They add up to more than 69 because 12 studies cover both of the first two: $43 + 26 - 12 = 57$, and $57 + 9 + 1 + 1 + 1 = 69$.

### Step 3: Learn the 30 misuses

The paper numbers them M1 to M30 (p. 12, Table 4). The groups below are mine. The descriptions are on pages 12 to 18.

**Group A: secrets and randomness**

| ID | Misuse | What goes wrong |
|---|---|---|
| M1 | Poor key management | A key written in the code, reused or too short can be found or guessed |
| M2 | Poor storage of credentials | Passwords or tokens in plain text, files or the app itself can be stolen |
| M3 | Weak random numbers | A fixed or predictable seed gives predictable keys |
| M5 | Weak password-based encryption | A fixed salt or few iterations make guessing cheap |

**M5 by hand.** To test one guessed password, an attacker must repeat all the iterations:

$$\text{work} = \text{guesses} \times \text{iterations}$$

For a million guesses, 1 iteration costs a million steps and 1,000 iterations cost a billion. The user waits for only one login, while the attacker pays for every guess. The review reports fewer than 1,000 iterations and salts under 64 bits as misuses (p. 14). My take: treat 1,000 as the paper's minimum, not as today's advice, and check current guidance. The formula is my explanation, not the paper's.

**Group B: encryption choices**

| ID | Misuse | What goes wrong |
|---|---|---|
| M4 | Unsafe encryption settings | An unsafe mode, a predictable starting value or weak padding leaks information |
| M6 | Outdated algorithms | Ciphers such as DES and RC4, and hashes such as MD5 and SHA-1, were once considered secure and now have known weaknesses |

**M4 by hand.** A common unsafe mode is *Electronic Codebook* (ECB), which encrypts every block separately (p. 14). Suppose the app encrypts three orders, each filling one block:

| Order | With ECB | With a fresh random start |
|---|---|---|
| latte | `9F2A` | `5B07` |
| latte | `9F2A` | `71C4` |
| mocha | `E05B` | `3D88` |

The letters are invented. With ECB, the thief cannot read "latte" but can see that the first two customers ordered the same thing. Equal inputs give equal outputs, so the *pattern* survives. Other modes mix in a random *initialization vector*, which is why a fixed one is also a misuse.

**Group C: the connection**

| ID | Misuse | What goes wrong |
|---|---|---|
| M7 | Not checking the server's name | Any genuine certificate is accepted, even someone else's |
| M8 | Not checking the certificate | A fake certificate is accepted |
| M9 | Unsafe socket | The connection is created without a name check |
| M10 | Old TLS version | TLS 1.0 and 1.1 have known attacks; 1.2 is the recommended minimum (p. 15) |
| M11 | Ignoring errors | The check fails, the error is swallowed, and the app carries on |
| M12 | No SSL or TLS at all | Messages travel as readable text |

![Skipping the name check lets an impostor sit in the middle, and everything still seems to work.](figures/security-api-misuse/impostor.png)

**Why M7 is so easy to miss.** The impostor passes messages on to the real server, so the orders arrive and the tests pass. Nothing looks broken. This is a *man-in-the-middle* attack (pp. 2-3). A developer may switch the check off to silence an error while testing, then forget it (my example).

**Group D: logging in through another service**

OAuth has three roles: the *user*, the *service provider* that holds the account, and the *relying party*, which is the app asking for access (p. 9). In the common flow, the provider gives the app a short-lived *code*, and the app exchanges it for an *access token*, which works like a hotel key card.

| ID | Misuse | What goes wrong |
|---|---|---|
| M13 | Missing or weak `state` value | The app cannot tell whether it started this login |
| M14 | Trusting a call made inside the app | The user controls the app, so the answer can be changed |
| M15 | Unsafe redirection | The login page opens where a bad app can watch it |
| M16 | Missing authentication | One side never checks who the other is |
| M17 | Unsafe grant type | The *implicit* flow hands over a token not tied to one app |
| M18 | No PKCE (Proof Key for Code Exchange) | A stolen code can be exchanged by the thief |

**M13 in steps.** Before sending Ana to log in, the app stores a random `state` in her session, say 7Q4. The reply must bring back 7Q4. An attacker who tricks her browser into sending a forged reply does not know that value, so the app rejects it. The paper calls the attack *cross-site request forgery* (p. 16).

**M18 in steps.** PKCE proves that whoever exchanges the code is whoever asked for it (p. 17):

$$\text{challenge} = \text{hash}(\text{verifier})$$

1. The app invents a secret *verifier* and sends only its hash, the *challenge*.
2. The provider returns a code. A thief copies it.
3. To exchange the code, you must show the verifier. The provider hashes it and compares.
4. The thief has the code but not the verifier. A hash cannot easily be run backwards, so the challenge does not help.

The paper says only that the two values are cryptographically linked. The hash version is my simplified explanation.

**Group E: phone and web framework checks**

| ID | Misuse | What goes wrong |
|---|---|---|
| M19 | Fingerprint not tied to cryptography | The app only hears "yes" instead of unlocking a key |
| M20 | No authorization | Any logged-in user can open the page |
| M21 | Wrong authorization rule | The rule exists but lets the wrong people in |
| M22 | Calling a more powerful method | The page is protected, but the code behind it does something the user may not |
| M23 | Checking the phone on the phone | A tampered app can skip its own check |
| M24 | Sending only part of the result | The server cannot notice what was replaced |
| M25 | Making the one-time number on the phone | An old result can be sent again |
| M26 | Flawed checking on the server | A tampered result is accepted |
| M27 | Using the test server | It is not meant for real use |
| M28 | Missing or wrong API key | The check fails, perhaps without notice |
| M29 | Using the deprecated API | It returns only an error |
| M30 | Checking only at first launch | The app can be tampered with afterwards |

**One idea explains many of these (my take): never let the thing being checked do the checking.** M14, M23 and M25 all trust a device that the attacker may control.

### Step 4: Understand how detectors work

Nearly every detector has the same parts (pp. 18-19, Figure 9):

![Rules are prepared once, then each program is compared with them.](figures/security-api-misuse/detector.png)

**Choice 1: describe good use or bad use?** (p. 21; p. 23, Table 5)

| Pattern | Raises an alarm when | If the description is incomplete | Studies |
|---|---|---|---|
| Normal | the code does *not* match good use | Safe code is flagged: a false alarm | 12 |
| Misuse | the code *does* match bad use | Unsafe code passes: a miss | 54 |

It is like a guest list against a list of banned people. Forget a name on the guest list and a friend is stopped. Forget a name on the banned list and a troublemaker walks in. Most studies chose misuse patterns to avoid too many false alarms (p. 21).

**Choice 2: fixed rules or templates?** Hard-coded rules, such as "no constant keys", are simple to write but hard to extend. Templates describe use more abstractly, as a small language, a graph, a state machine or code learned from examples (p. 22). CrySL, for instance, is a language in which experts write down correct use, and CogniCrypt is a tool that checks Java code against it. CryptoLint instead has six misuse rules built in (pp. 22-23).

**Choice 3: read the code or run it?** (pp. 23-25)

| Method | How | Good at | Weak at |
|---|---|---|---|
| Static | reads code without running it | covering lots of code quickly | false alarms about things that never happen |
| Dynamic | runs the program and watches | real behaviour, few false alarms | slow, and misses code that did not run |
| Hybrid | often static first, then runs the suspects | confirming that a finding is real | needs both kinds of setup |

**The heart of static analysis is a simple question: which values can reach this call?** Following them is called *data flow analysis*. If it stays inside one function it is *intra-procedural*. If it follows values between functions it is *inter-procedural*, which catches more complex mistakes (p. 23). *Backward slicing* starts at the call and walks back, keeping only the lines that matter (p. 24).

**The three machine learning studies** turn code into numbers and then sort it into correct or incorrect. They used API call sequences, word importance scores and graphs of the code (p. 26). One of them took its training labels from CogniCrypt, so its results depend on how good that tool is (pp. 26-27).

### Try it in code

This toy static detector, written for this note, looks for three misuses in café code. It reads the code as a tree and never runs it:

```python
import ast

cafe = '''
key = "cafe-key-1234567"
a = AES.new(key, AES.MODE_ECB)
b = AES.new(make_key(), AES.MODE_GCM)
c = hashlib.new("MD5", order)
d = hashlib.new("md5", order)
'''

def check(code):
    tree = ast.parse(code)
    # Data flow: names that hold a constant
    fixed = {n.targets[0].id for n in ast.walk(tree)
             if isinstance(n, ast.Assign)
             and isinstance(n.targets[0], ast.Name)
             and isinstance(n.value, ast.Constant)}
    for n in ast.walk(tree):
        if not isinstance(n, ast.Call):
            continue
        name = ast.unparse(n.func)
        args = [*n.args, *(k.value for k in n.keywords)]
        args = [ast.unparse(a) for a in args] or [""]
        if name == "AES.new" and args[0] in fixed:
            print(n.lineno, "M1 constant key")
        if name == "AES.new" and "ECB" in str(args):
            print(n.lineno, "M4 ECB mode")
        if name == "hashlib.new" and args[0] == "'MD5'":
            print(n.lineno, "M6 broken hash")

check(cafe)
# 3 M1 constant key
# 3 M4 ECB mode
# 5 M6 broken hash
```

**Now find its mistake.** Line 6 is just as unsafe as line 5, but "md5" is in lowercase and the rule expects capitals. Real tools had this very flaw: one study generated over 20,000 test cases and found that some tools missed insecure algorithms written in lowercase (p. 27, S34). The fix here is `args[0].upper()`.

It has a second gap. If `make_key()` returned a fixed string, the detector would say nothing, because it does not look inside other functions. That is what inter-procedural analysis is for.

### Step 5: Measure a detector

The review counts two kinds of measure: how well a tool detects, and how much time and memory it needs (p. 28). It names the measures but does not write out formulas. These are the standard definitions.

Every checked call lands in one of four boxes:

| | Tool raises an alarm | Tool stays quiet |
|---|---|---|
| **Really a misuse** | true positive, $TP$ | false negative, $FN$: a miss |
| **Really fine** | false positive, $FP$: a false alarm | true negative, $TN$ |

$$\text{recall} = \frac{TP}{TP + FN} \qquad \text{precision} = \frac{TP}{TP + FP}$$

- **Recall** asks: of the real misuses, how many were found? It is also called the true positive rate.
- **Precision** asks: of the alarms, how many were real?

$$\text{false positive rate} = \frac{FP}{FP + TN}$$

- **False positive rate** asks: of the safe calls, how many were wrongly flagged?

**By hand.** The café app has 20 calls, of which 8 are misuses. A tool raises 10 alarms, and 6 are right. So $TP = 6$, $FP = 4$, $FN = 2$ and $TN = 8$.

| Measure | Calculation | Result |
|---|---|---|
| Recall | $6 / (6 + 2)$ | 75% |
| Precision | $6 / (6 + 4)$ | 60% |
| False positive rate | $4 / (4 + 8)$ | 33% |

**Why not just one number?** A tool that flags everything has perfect recall and is useless. A tool that flags one certain case has perfect precision and misses the rest. You need both.

### Why the test data must look like real life

The review warns that results are inflated when test data has an unrealistic mix of good and bad cases, called *spatial bias*, or when the training data includes knowledge from the future, called *temporal bias* (p. 31). The calculation below is mine and shows why the mix matters.

Let $\pi$ be the share of calls that are really misuses, $R$ the recall and $F$ the false positive rate:

$$\text{precision} = \frac{\pi R}{\pi R + (1 - \pi) F}$$

The top is the share of all calls that are *correct* alarms. The bottom adds the *false* alarms, which come from the remaining $1 - \pi$ of safe calls.

**By hand,** with the same tool, $R = 0.75$ and $F = 1/3$:
1. **40% misuses:** $0.30 / (0.30 + 0.20) = 60\%$, as before.
2. **10% misuses:** $0.075 / (0.075 + 0.30) = 20\%$.
3. **1% misuses:** $0.0075 / (0.0075 + 0.33) = 2.2\%$.

![The same tool, with the same recall and false positive rate, on three mixes of code (my calculation, not data from the paper).](figures/security-api-misuse/baserate.png)

The tool did not change, yet in the last case about 44 of every 45 alarms are false. A benchmark with many misuses would have hidden that.

## Results

### Which APIs get attention

**What they did.** They counted which security APIs the 69 studies examined.

![Studies per security API (data: p. 7, Table 3).](figures/security-api-misuse/studies.png)

**What they found.** Cryptography, SSL and TLS take up 83% of the studies (p. 29). Over 70% focus on Java (p. 29). Python has 3 studies, and JavaScript and Go have 1 each (p. 7).

**What it means.** Little attention does not mean little danger. Spring Security was the most popular topic among Java developers in one study of secure coding questions on Stack Overflow, yet only one paper here examines it (p. 29).

### How common is misuse?

**What they did.** They collected findings from 50 studies that examined real software (p. 10). The *misuse rate* is the share of programs with at least one misuse (p. 11).

**What they found** (p. 2; p. 11):

| What was examined | Result |
|---|---|
| Ten thousand Android apps | about 95% had a cryptography misuse |
| Over two thousand open-source Java projects | 72% had one |
| Cryptography in Android apps, across studies | 25% to 100% |
| SSL in Ubuntu programs, across studies | 7% to 100% |
| Code snippets on developer forums | 48% to 90% |

**Why do the ranges differ so much?** The authors give five reasons: dataset size, where the data came from, when it was collected, which misuses were counted, and the detection method (pp. 11-12).

**What it means.** Misuse is common, but there is no single true percentage. "At least one misuse" also does not mean "can be attacked". One study first reported a 100% misuse rate for SafetyNet, then tried real attacks and found that only a small set of apps could be exploited (p. 12, S69).

### Which misuses come up most

**What they did.** They counted how many studies look at each misuse (p. 13, Figure 7), and separately which misuse each study found most often in real software (p. 13, Figure 8).

**What they found.** The most *studied* are poor key management (M1, 32 studies), unsafe encryption settings (M4, 31) and poor certificate checks (M8, 28), adding up the bars in Figure 7. The most *common in real software* differ by API. The leading misuse was broken hash algorithms for cryptography, poor certificate validation for SSL and TLS, a missing or misused `state` for OAuth, and missing or weak cryptography for fingerprint login (p. 12).

**What it means.** These are mostly ordinary mistakes, not clever puzzles: an old name, an empty check, a forgotten value. That is good news, because simple rules can catch many of them (my take).

### Where the bad code comes from

- **Copied snippets.** In one study, 15% of Android apps contained security code from Stack Overflow, and 98% of those had a misuse (p. 11, S45).
- **Libraries.** Three studies found that third-party libraries were the main source of misuse in Android apps and popular Python projects (p. 20).
- **Official examples.** One large provider's own sample code left out the OAuth `state` value (p. 16).
- **Defaults.** In Java's cryptography API, asking for AES without naming a mode gives ECB (p. 32).

**What it means (my take).** "The developer was careless" is a poor explanation. The unsafe path is often the easy one, so better defaults and examples could prevent mistakes before any detector runs.

### How the field detects misuse

| Question | Answer | Source |
|---|---|---|
| Where do the rules come from? | 63 studies use API specifications, 6 learn from code examples | p. 19, Figure 10a |
| How automatic is it? | 57 semi-automated, 6 automated, 6 manual | p. 21 |
| Which algorithm? | 66 rules or patterns, 3 machine learning | p. 21 |
| How do those 66 analyse programs? | 44 static, 9 dynamic, 13 hybrid | p. 23, Figure 12b |
| What does the developer get? | 69 give alarms; 4 also trace the source, 4 give advice, 4 offer a fix | p. 20 |

**What it means.** The usual tool is a static checker with expert-written rules that only raises alarms. It is easy to understand but must be updated by hand whenever advice changes. SHA-1 was once considered safe (p. 19).

### How well are detectors tested?

**What they found.**
- Only 25 studies ran experiments to measure detection performance (p. 26), and only 7 studies used public benchmarks (p. 27).
- There are 9 public benchmarks. Only 5 were made for security API misuse, and 3 of those 5 are synthetic (p. 30).
- All of them are limited to some Java cryptography, SSL and TLS cases (p. 27).
- Three studies tested tools with people: 39, 8 and 53 developers. Security advice could improve their code (p. 27).

| Benchmark made for this problem (p. 28, Table 7) | Cases | Kind |
|---|---|---|
| CryptoAPI-Bench | 181 | synthetic |
| Its extended version, for dynamic tools | 198 | synthetic |
| ApacheCryptoAPI-Bench | 120 | real projects |
| Braga et al. | 384 | synthetic |
| Fischer et al. | 16,346 | real snippets |

**What it means.** Two tools tested on different data cannot be ranked fairly (my take). None of the reviewed studies explicitly considered the two biases explained above (p. 31).

### What developers do with the warnings

**What they found.** When researchers reported misuses, developers acknowledged 71%, 52% and 20% of them in three studies (p. 32). Some ignored findings in test or archived code. Others wanted to see a working attack first. Some agreed but could not fix the problem, for example because older systems still had to work (p. 32).

**What it means (my take).** A correct alarm is not yet a safer program. A useful tool also shows *why it matters here* and *what to change*.

### The 14 open problems

The authors sort them into three groups (pp. 29-33, Figure 14):

| Group | Open problems |
|---|---|
| Coverage | few kinds of security API; ML-based security APIs such as face login; few languages; no tools that follow code across languages; weak benchmarks |
| Technical | little machine learning; little use of language models; rules that fall behind changing APIs; no standard way to evaluate |
| People | tools that miss what developers expect; few user studies; little help with repair; confusing APIs and documents; weak training |

**A live example of change.** Two of the six APIs, Fingerprint and SafetyNet Attestation, are already deprecated, and no reviewed solution had been adapted to their replacements, Biometrics and Play Integrity (p. 31).

## How far to trust it

**What the authors admit (p. 33)**
- Relevant studies may have been missed, although they used three databases and followed citations.
- Choosing studies and extracting data involve judgement. They used written criteria and discussed disagreements.

**What I would add (my take)**
- **The evidence stops in 2022.** The search ran in November 2022 (p. 5). Later papers appear in the discussion, but not among the 69. "Only 3 machine learning studies" describes that date, not today, so search again before calling something a gap.
- **Misuse rates are not attack rates.** They mix different datasets, rules and tools, each with its own false alarms. Do not average them.
- **Studies overlap.** Several reuse CrySL, CogniCrypt or CryptoLint (pp. 22-24), so 69 studies are not 69 independent opinions.
- **Counting studies measures attention, not quality.** The review does not rank the tools.
- **Some of the advice is broad.** RSA and ECC are listed as examples of insecure asymmetric ciphers (p. 14), while page 13 gives minimum key lengths for both. My reading is that the setup matters, not the name.

**Small inconsistencies in the paper.** None changes the main story, but check them before citing:

| Topic | One place | Another place |
|---|---|---|
| Studies using code examples | 3 (p. 19, text) | 6 (p. 19, Figure 10a; section 6.1 also names six: S2, S18, S29, S45, S46, S65) |
| Static studies | 42 (p. 34) | 44 (p. 23, adding up Figure 12b) |
| Performance measures | 10 (pp. 1, 28) | 11 (p. 34) |
| Technical challenges | "five" (p. 30) | four are described (pp. 30-31) |
| Name of M4 | insecure algorithms (p. 12, text) | insecure configurations (p. 12, Table 4) |
| ApacheCryptoAPI-Bench | 120 cases (p. 28) | 79 + 42 = 121 (same row) |

This note uses 6 and 44, because they make the totals add up to 69: $63 + 6$, and $44 + 9 + 13 + 3$.

**Verdict (my take):** an excellent map of the mistakes and methods, and a good checklist. Use the lists with confidence. Treat the counts as a picture of research up to 2022.

## Use it

**Weekend experiment: a tiny misuse checker**
1. Start from the code above and fix the lowercase bug.
2. Write 20 short Python snippets of your own: 8 with a misuse and 12 safe. Include two where the constant key comes from another function.
3. Write the correct answers down *before* running the checker.
4. Calculate recall, precision and false positive rate.
5. Add one rule, run it again, and see which number improved and which got worse.

You will have learned it when you can explain why your precision would fall on real code.

Only check your own code or code you have permission to test.

**A checklist for your own projects, by misuse number**
- Keep keys and passwords out of the code and the repo (M1, M2).
- Use the library's secure random generator and do not set its seed yourself (M3).
- Name the encryption mode yourself. Never rely on the default (M4).
- Leave certificate and name checks on, even while testing (M7, M8).
- Never leave an error handler empty around a security check (M11).
- For login through another service, use the code flow with `state` and PKCE (M13, M17, M18).
- Do the deciding on the server, not on the user's device (M14, M23).
- Before copying a snippet, check each security setting in the official documentation.

Thesis and build ideas are in [ideas.md](../ideas.md).

## Connections

- **Related note:** [What Must an Agent Remember to Undo Its Work?](agent-undo.md). That paper supplies a way to take back one early edit and keep the later ones. This review shows a place where it might help: an insecure choice that later code depends on. Joining them is my idea, not a claim from either paper.
- **Shared pattern to watch (my take):** both weigh *acting wrongly* against *holding back*. There it is a wrong repair against a deferral. Here it is a false alarm against a miss.
- **Read next, all cited by this paper (pp. 34-37):**
  - Krüger et al. 2019, *CrySL*: how experts can write down correct use.
  - Rahaman et al. 2019, *CryptoGuard*: static detection on very large Java projects.
  - Mousavi et al. 2024, *An Investigation into Misuse of Java Security APIs by Large Language Models*: the same problem when a model writes the code.
  - Pendlebury et al. 2019, *TESSERACT*: why unrealistic test data inflates results.

## Quiz

Answer from memory first, then open the answer.

**Q1.** An app uses a flawless encryption library but is still unsafe. How is that possible?

<details><summary>Answer</summary>

The library is fine but was misused, for example with a key written in the code. Misuse means breaking the API's rules for inputs, outputs or context.

</details>

**Q2.** A certificate is genuine, unexpired and signed by a trusted authority. Why might the app still have to refuse it?

<details><summary>Answer</summary>

It may belong to a different server. The name on it must match the one the app wanted. Skipping this is M7 and allows a man-in-the-middle attack.

</details>

**Q3.** Why does ECB mode leak information even if nobody can find the key?

<details><summary>Answer</summary>

It encrypts blocks separately, so equal blocks give equal results. An observer can see repetition without reading the content.

</details>

**Q4.** A detector describes only *correct* use, and its description is incomplete. Will it tend to give false alarms or misses? What about one that describes *incorrect* use?

<details><summary>Answer</summary>

The first gives false alarms, because unusual but safe code does not match. The second gives misses, because an unlisted mistake is not recognised.

</details>

**Q5.** A tool checks 50 calls, 10 of them misuses. It raises 12 alarms and 9 are right. Find the recall and the precision.

<details><summary>Answer</summary>

Recall is 9 of 10, or 90%. Precision is 9 of 12, or 75%.

</details>

**Q6.** That tool is then used on real code where misuses are much rarer. Recall and false positive rate stay the same. What happens to precision, and why?

<details><summary>Answer</summary>

It falls. There are far more safe calls, so the same false positive rate produces many more false alarms for each real one.

</details>

**Q7.** An app checks on the phone that the phone was not tampered with. What is wrong, and what should it do instead?

<details><summary>Answer</summary>

A tampered app can skip or change its own check. The full signed result should go to the server, which decides. This is M23.

</details>

## In my own words

<!-- Only the owner writes here. 2-3 sentences. -->
