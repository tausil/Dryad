# A Field-Validated Framework Integrating Digital Twins and Augmented Reality for Pedestrian Blind-Spot Safety Assistance

## Details

| Item | Value |
|---|---|
| Title | A Field-Validated Framework Integrating Digital Twins and Augmented Reality for Pedestrian Blind-Spot Safety Assistance |
| Authors | Tao Yu, Kaito Morita, Kei Sakaguchi, Firooz B. Saghezchi, Haris Gacanin |
| Year | 2026 |
| Link | [arXiv 2612.46748](https://arxiv.org/abs/2612.46748) |
| Version read | v1, 29 December 2026, all 13 pages |
| Peer review | Not stated; carries an IEEE copyright notice (p. 1) |
| Topic | augmented reality, digital twins, pedestrian safety |
| Status | `reading` |
| Licence | arXiv non-exclusive licence for the paper, so none of its text or figures are reused; CC BY-SA 4.0 for this note |

This is a study note, not the paper. The figures and code are made for this note. Page numbers refer to the arXiv PDF.

## In one minute

**Problem.** At a blind corner you cannot see the car that is coming. AR glasses can draw it for you, but the cue is useful only if it is in the right place, recent, and still there when you walk from one roadside sensor to the next.

**Idea.** Roadside units watch the road and predict each hidden vehicle a moment ahead. A wider system looks at where you are walking and prepares the next unit early. The glasses check the age of every observation and remove a cue that is too old.

**Result.** Waiting for the link to fail before switching left a gap in fresh data on all 24 trips, with a median of 2.21 s. Switching ahead of time, using distance and walking direction, left a gap on 1 of 24 (p. 11, Table V). In all 14 conflict trips, the warning came before the vehicle could be seen, by a median of 8.32 s (p. 11).

**The lesson.** A warning system must know when its information has expired, and must say so. This study tested the equipment. It did not test whether people cross more safely.

## Background

- **Augmented reality (AR):** computer graphics drawn over the real view, here through glasses.
- **Digital twin:** a live digital copy of something real. Here it is a model of the road with the people and vehicles on it.
- **Roadside unit (RSU):** a box beside the road with sensors, a computer and a radio link.
- **LiDAR:** a sensor that measures distance with laser light and gives a 3D picture of points.
- **Line of sight:** a straight view with nothing in the way. A vehicle behind a building is *occluded*.
- **Pose:** where the head is and which way it faces.
- **Drift:** small tracking mistakes that add up as you walk.
- **Registration:** lining up the drawn object with the real one.
- **Latency:** the delay between seeing something and showing it.
- **Handover:** moving the connection from one access point to the next.
- **Hysteresis:** a margin that must be beaten before switching, so the system does not flip back and forth.
- **Median and IQR:** the middle value, and the range holding the middle half of the values.

## How it works

### The running example

This example is mine, using the paper's settings. Mika walks toward a blind corner wearing the glasses. A car comes from the side at 20 km/h, which is 5.56 m/s. Mika is halfway between roadside unit A, 30 m behind, and unit B, 30 m ahead.

### Who does what

![The roadside unit handles every warning. The wide-area twin only manages moves between units.](figures/ar-blind-spot/system.png)

The split follows urgency (pp. 3-5). A warning cannot wait for a distant server, so the nearby unit makes it. Choosing the next unit can take longer, so the wide-area twin does that. If the server fails, the unit beside you still warns you.

### The symbols

| Symbol | Meaning | For Mika |
|---|---|---|
| $W$ | radius of the danger circle around the pedestrian | 2 m |
| $\tau_i$ | predicted time until vehicle $i$ enters that circle | 8 s, then 4 s |
| $d_i$ | distance to roadside unit $i$ | 30 m to both |
| $\theta_i$ | angle between walking direction and unit $i$ | 180° to A, 0° to B |
| $S_i$ | score of unit $i$; higher is better | worked out below |
| $\eta$ | margin needed to switch | 0.15 |
| $T_v$ | oldest observation the glasses accept | 0.5 s |

### Step 1: Decide which vehicles matter

The unit first asks whether a building blocks the view between the person and the vehicle. For a hidden one, it predicts both paths up to 10 s ahead and finds the first moment they come within 2 m (p. 3, Eqs. 2-3):

$$\tau_i = \inf \{ s \in [0, 10] \mid D_i(s) < W \}$$

Read it as: the earliest time $s$, within the next 10 seconds, when the predicted distance $D_i$ is less than $W$. If that never happens, $\tau_i$ is infinite and there is no conflict warning.

| Level | When | What the glasses show |
|---|---|---|
| 1 | hidden and tracked, conflict not within 10 s | a box around the vehicle |
| 2 | conflict in 5 to 10 s | box, type, direction and time left |
| 3 | conflict within 5 s | box, what to do, direction and time left |

This is Table I (p. 4) in new words. At 8 s Mika sees level 2. At 4 s it becomes level 3.

**Why 5 seconds?** After the average delay of 175.7 ms, about 4.82 s remain. The authors compare this with a lab study where walkers needed 0.46 to 0.57 s to stop on a visual signal (p. 4). Reading and understanding an instruction on a street will take longer than reacting to that signal (my take).

### Step 2: Draw the box in the right direction

Two mistakes move the box: thinking the person stands somewhere else, and thinking the head faces another way. Together they give (p. 5, Eq. 6):

$$e_{reg} \approx \sqrt{e_p^2 + (d\,\theta_e)^2}$$

Here $e_p$ is the position error, $\theta_e$ is the direction error in radians, and $d$ is the distance to the vehicle. The two are squared and added, like the sides of a right triangle, because they are assumed to be independent.

**By hand.** Take a position error of 0.085 m and a direction error of 1°, which is 0.01745 radians. At 20 m the direction part is $20 \times 0.01745 = 0.349$ m. The total is $\sqrt{0.085^2 + 0.349^2} = 0.36$ m.

**What the shape tells you.** Position error stays the same at any distance. Direction error grows with distance. So correcting position with LiDAR helps most nearby, while far vehicles depend on the headset's sense of direction, which this system does not correct (my take).

### Step 3: Draw the vehicle where it is now

By the time an observation reaches the glasses, the car has moved. At 20 km/h and a delay of 0.1757 s, it has moved $5.56 \times 0.1757 = 0.98$ m.

![The glasses draw the vehicle between where it was seen and where it is forecast to be.](figures/ar-blind-spot/delay.png)

The unit therefore sends two positions: where the vehicle was seen and where it should be 0.5 s later. The glasses pick the point in between that matches the measured delay (p. 5, Eq. 8). The fraction of the way along is

$$a = \frac{0.1757}{0.5} = 0.35$$

If the forecast is off by 0.48 m, which was the average in 20 samples, only 35% of that error reaches the screen: about 0.17 m (p. 10). A short delay therefore also makes a poor forecast less harmful (my take).

### Step 4: Choose the next roadside unit early

Each unit gets a score from closeness and direction (p. 6, Eq. 11):

$$S_i = 0.85\left(1 - \frac{d_i}{60}\right) + 0.15\cos\theta_i$$

The cosine is 1 when a unit is straight ahead, 0 when it is to the side and -1 when it is behind. So walking toward a unit raises its score.

**By hand.** Mika is 30 m from both.

| Unit | Closeness part | Direction part | Score |
|---|---|---|---|
| A, behind | $0.85 \times 0.5 = 0.425$ | $0.15 \times (-1) = -0.15$ | 0.275 |
| B, ahead | $0.85 \times 0.5 = 0.425$ | $0.15 \times 1 = 0.15$ | 0.575 |

B leads by 0.30, more than the margin of 0.15, so the switch is ordered now. With distance alone both score 0.5, so nothing happens until Mika has walked further.

**How much earlier?** The paper solves for both switching points and gets 9.79 m (p. 6, Eq. 13). You can check it. Each metre walked toward B changes the distance-only lead by $2/60$, so reaching 0.15 takes 4.5 m past halfway. With heading, the lead at halfway is already 0.30. It was 0.15 at a point $0.15 \times 60 / (2 \times 0.85) = 5.29$ m *before* halfway. The difference is $4.5 + 5.29 = 9.79$ m.

### Step 5: Throw away old information

A cue stays only while its observation is at most 0.5 s old. That equals five updates at 10 per second (p. 7). After that the glasses remove everything and show that help is unavailable. Repeated or late messages cannot make an old observation count as new.

The **freshness gap** is the time with nothing valid to show (p. 9):

$$\text{gap} = \max(0,\; t_{new} - t_{old} - T_v)$$

Here $t_{old}$ is when the old unit last observed the vehicle, and $t_{new}$ is when the new unit's first update appears. If the new one appears 0.3 s after the last old observation, the gap is $\max(0, 0.3 - 0.5) = 0$. If it takes 2.71 s, the gap is 2.21 s.

![A cue lasts half a second without new data. Switching late leaves a gap. The 2.21 s is the reactive median (data: p. 11, Table V); the proactive timing is an example.](figures/ar-blind-spot/gap.png)

**Why not just leave the old box on screen?** It would point at a place the car has left. **Why not simply clear the screen?** An empty view could look like a clear road (p. 3). That is why the "unavailable" notice matters.

### Try it in code

This toy version, written for this note, covers steps 4 and 5:

```python
from math import cos, radians

def score(distance, angle, heading=True):
    near = 1 - distance / 60
    if not heading:
        return near
    return 0.85 * near + 0.15 * cos(radians(angle))

def switch_point(heading, apart=60, margin=0.15):
    walked = 0
    while walked < apart:
        old = score(walked, 180, heading)
        new = score(apart - walked, 0, heading)
        if new > old + margin:
            return round(walked, 2)
        walked += 0.01

def gap(last_old, first_new, limit=0.5):
    return round(max(0, first_new - last_old - limit), 2)

early = switch_point(True)
late = switch_point(False)
print(early, late, round(late - early, 2))
print(gap(0, 0.3), gap(0, 2.71))
```

It prints:

```
24.71 34.5 9.79
0 2.21
```

## Results

The system ran on a campus in Tokyo with four roadside units and one headset (p. 7). Some results come from live walks. The comparison of switching methods *replays* recorded logs through the real software (p. 7), so the three methods face the same walks.

### Is the box in the right place?

**What they did.** One set of 20 walks followed a 50 m route. Another ten walks stopped at six measured marks, and the wearer looked at a target, turned away and looked back (pp. 9-10).

**What they found** (p. 10):

| Measure | Headset only | With roadside LiDAR |
|---|---|---|
| Mean position error at the end of 20 walks | 3.10 m | 0.08 m |
| Median position error over ten walks | 1.66 m | 0.085 m |

The angle error was 0.76° facing the target and 1.71° during a head turn. At 20 m, the second is about 0.60 m.

**What it means.** A few metres of drift would put a warning on the wrong side of a street. Outside help fixes position. Turning the head is now the larger problem (my take).

### Does allowing for delay help?

**What they did.** They measured 1,000 updates, then compared drawing with and without the forecast on 85 vehicle passes, including turns, braking and added network delay (p. 10).

**What they found.** The delay averaged 175.7 ms, of which 146.9 ms was the roadside unit's own processing. Wi-Fi took only 19.2 ms. The forecast reduced the error on all 85 passes. On straight paths at 15 km/h:

| Network condition | Without forecast | With forecast |
|---|---|---|
| Normal | 0.735 m | 0.114 m |
| 200 ms added | 1.563 m | 0.144 m |
| 100 ms added, varying by 50 ms | 1.152 m | 0.124 m |

**What it means.** A faster network alone would help little, because most of the delay is computing. Knowing the delay matters almost as much as reducing it (my take).

### Does switching early keep the warning alive?

**What they did.** They compared three rules on 24 matched sets of trips: distance and heading, distance only, and waiting until the link fails (pp. 8-9).

![Using heading starts the switch about 10 m earlier than distance alone (data: p. 11, Table V).](figures/ar-blind-spot/switch.png)

**What they found** (p. 11, Table V):

| Outcome | Distance and heading | Distance only | Wait for link loss |
|---|---|---|---|
| Time to switch, median | 0.319 s | 0.380 s | 2.647 s |
| Trips with a gap | 1 of 24 | 4 of 24 | 24 of 24 |
| Gap, median | 0 s | 0 s | 2.21 s |
| Time ready before the first warning, normal release | 11.12 s | 2.99 s | too late by 5.02 s |
| Urgent warnings on time | 14 of 14 | 14 of 14 | 14 of 14 |

**What it means.** Switching *before* the link fails is what removes the gap. Heading adds spare time: about 11 s instead of 2 to 3 s. Look at the last row too. Every method still gave the urgent warning on time, by the paper's rule of more than 0.5 s left (p. 9). On these routine trips, the early switch bought margin and an unbroken cue, and did not rescue a missed urgent warning.

**When tracking is lost as well.** In 12 extra trips, the researchers cut the old unit's tracking 1.2 s before the switch (p. 9). Distance only still gave the urgent warning on time in 6 of 6. Waiting for link loss managed 4 of 6 (p. 12). So the slow switch can cost a warning when something else goes wrong too. The full method was not part of this test.

### Does it warn early, and only when it should?

**What they found.** With the full method, all 14 conflict approaches had a warning before the vehicle could be seen, with a median lead of 8.32 s (p. 11). On 21 approaches with no conflict, counting all three methods, there was one false high-level warning. All nine yielding trips cleared the cue, with a median of 0.56 s.

**How sure is this?** 14 of 14 sounds perfect, but the sample is small. The paper's 95% interval runs from 76.8% to 100% (p. 11). You can find the lower end yourself: it is the success rate at which 14 successes in a row would happen only 2.5% of the time, and $0.768^{14} \approx 0.025$.

**What happens with faster cars?** The median vehicle was first tracked 44.76 m from the meeting point. At 40 km/h, or 11.1 m/s, that leaves $44.76 / 11.1 = 4.03$ s, so the first warning is already urgent. To give the full 5 s, the system must track the car at least $11.1 \times 5 = 55.6$ m away (p. 11). This is a calculation, not a drive at that speed.

### What happens when something breaks?

**What they did.** They cut the wireless link five times, stopped the sensing five times and disconnected the main server in five more approaches (p. 9).

**What they found** (p. 12):

| Failure | Cue removed after, median | Back after repair, median |
|---|---|---|
| Wireless link cut | 0.546 s | 0.238 s |
| Sensing stopped | 0.578 s | 0.212 s |
| Main server lost | not removed; local warnings continued in all 5 | moving to another unit needs the server |

**What it means.** The glasses failed in the safe direction, close to the 0.5 s limit. The second row matters most. The link still worked, so a check for "connected" would have passed. Only checking the *age of the data* caught it (my take).

## How far to trust it

**What the authors say**
- Testing how pedestrians respond to the cues is future work (p. 12).
- Only the first three of eight failures in their table were tested. Forged and replayed messages, lost clock time and lost head tracking are design plans (p. 7, Table II).
- Speeds above the campus limit of 20 km/h come from replay and calculation (pp. 7, 9). In a check, the replay overestimated the corrected error by 0.04 to 0.06 m (p. 11).

**What to notice as well (my take)**
- **The title says field-validated, and that covers the equipment.** No result shows that anyone made a safer choice.
- **One campus.** All three scenarios used its roads and its 20 km/h limit. The paper does not state how many people wore the glasses.
- **One vehicle at a time.** Each tested approach had at most one (pp. 8-9). Busy streets would test both the matching of vehicles and the amount of information on screen.
- **Scripted help.** In the six controlled transfers, a script supplied the vehicle track to the old unit (p. 6), so those show that the handover logic works, not that two real units see the same car.
- **Weather and night are not discussed,** although LiDAR and see-through displays can both be affected by conditions.
- **Security rests on a Wi-Fi password and a broker login** (p. 6). Signing each update would be needed before anyone relies on it.

**Would I rely on it? (my take)** For the engineering lessons, yes. For crossing a real street, no.

## Use it

**Weekend experiment: a cue that knows its age**
1. Make a small top-down page with one moving car behind a wall and one walking person.
2. Send the car's position ten times a second with a time on each message. Delay each by 0.2 s.
3. Draw two boxes: the last position received, and the position corrected with a 0.5 s forecast.
4. Add a button that stops the messages. Fade the cue, then replace it with "no data" after 0.5 s.
5. Measure both errors at three speeds and compare them with speed times delay.

You will have learned it when you can predict the uncorrected error before running it.

**Rules to borrow for any live display**
- Put the time of *observation* on every message, not only the time of sending.
- Decide how old is too old, and write the number down.
- Make "no data" look different from "nothing there".
- Keep the urgent loop close, and let it work when the server is gone.
- Prepare the next connection before the current one fails.

This note supports idea 3, *When the Warning Is Old*, in [ideas.md](../ideas.md).

## Connections

- **Related note:** [What Must an Agent Remember to Undo Its Work?](agent-undo.md). Both systems refuse to act when they cannot be sure. One defers a repair and the other removes a cue (my comparison).
- **Concept page now possible:** "knowing when not to answer", since two notes use it.
- **Read next, all cited by this paper (p. 13):**
  - Yehia et al. 2026, *ARCAS*: roadside LiDAR with a headset at a crossing.
  - Clérigo et al. 2024, *SafeARCross*: warning arrows and virtual traffic lights for pedestrians.
  - Morita et al. 2026: the authors' earlier version with one unit and one intersection.

## Quiz

**Q1.** Why does the roadside unit, and not the main server, create the warnings?

<details><summary>Answer</summary>

Warnings are urgent, so they are made close to the person. It also means they continue if the server is lost.

</details>

**Q2.** A car moves at 10 m/s and the delay is 0.2 s. How far off is an uncorrected box?

<details><summary>Answer</summary>

About $10 \times 0.2 = 2$ m behind the car.

</details>

**Q3.** You halve the position error, but boxes on far vehicles barely improve. Why?

<details><summary>Answer</summary>

At a distance, the direction error dominates, because it is multiplied by distance. Halving the position error does not touch it.

</details>

**Q4.** The last old observation was at 4.0 s and the new unit's first update appears at 4.9 s. What is the freshness gap?

<details><summary>Answer</summary>

$4.9 - 4.0 - 0.5 = 0.4$ s.

</details>

**Q5.** The Wi-Fi works, but the LiDAR has frozen and keeps sending its last picture. How do the glasses notice?

<details><summary>Answer</summary>

The observation time stops advancing. After 0.5 s the data is too old, so the cue is removed even though messages still arrive.

</details>

**Q6.** All three switching methods gave every urgent warning on time. So what did switching early improve?

<details><summary>Answer</summary>

It removed the gap in fresh data and gave the new unit more time before the first warning. It did not change the number of urgent warnings delivered on time in the routine trips. When tracking was also cut, waiting for link loss missed 2 of 6.

</details>

**Q7.** Someone says, "This proves AR glasses make crossing safer." What is wrong with that?

<details><summary>Answer</summary>

The study measured position, timing and continuity. It did not measure how pedestrians behave, which the authors leave for future work.

</details>

## In my own words

<!-- Only the owner writes here. 2-3 sentences. -->
