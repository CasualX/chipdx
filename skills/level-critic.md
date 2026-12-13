# Creating and critiquing Chip’s Challenge levels

Use this guide to design a new puzzle, improve an existing board, or review
someone else’s work. It works with a playable level, an editor, a recording,
a screenshot, or a written layout. No particular engine or checkout is
required to start. The optional references at the end cover ChipDX and
Pocket Wonders.

**What will the player have to figure out, and what stays interesting once
they do?** A winning run establishes solvability. A satisfying puzzle also
needs a memorable idea, consequential decisions, fair clues and purposeful
use of space.

## Establish the brief

- **Creation.** Take the level from concept through alternative layouts,
  testing, critique, revision and delivery.
- **Redesign.** First try the strategy the player reported. Identify what
  they enjoyed and which part they could bypass. Preserve the good part
  through layout changes and run the same test again.
- **Critique.** Leave the supplied level unchanged. Give concrete findings
  and testable revisions. When working from a picture or description, say
  which conclusions depend on unseen terrain, connections or engine rules.

Follow the requested audience, difficulty, ruleset and format. If the brief
just asks for fun puzzles, aim for experienced players who enjoy planning
several moves ahead. A tutorial can teach one interaction safely. An
advanced puzzle should still demand thought after the rule becomes clear.

Inspect a few representative levels when working on a set. Find out what
players already know, how much of the board they can see, and what a
restart costs. If the ruleset is unknown, name the assumptions that matter
to the design and flag any interactions that need verification.

## Design around a decision

1. **Find the identity.** Finish the sentence “This is the level where I
   had to …” Give the theme a job. A railway can make direction and return
   routes visible. A heist can explain why two characters share a limited
   supply of keys.
2. **Sketch the dilemma.** Describe two plausible moves, what each changes
   later, and the clue that lets the player predict the difference. For a
   reversible puzzle, describe which goals compete and how the player can
   experiment, learn and recover.
3. **Develop the interaction.** What does the player first learn? What
   changes the problem? How must they reconsider an earlier move or combine
   two discoveries? A single chamber can do all three. A compact standalone
   puzzle with many coupled choices may already be complete.
4. **Compare different layouts.** Vary connections, pushing sides, starting
   positions, resource availability and goal order. Play beyond the first
   discovery in each candidate. Choose the one that produces the most
   interesting decisions for the space and effort it asks of the player.
5. **Condense first, then build around the compact puzzle.** Fold corridors
   together, remove repeated setup and reuse working space. Add a second
   area when leaving the first in a particular state changes what can be
   done in the second. There is no board-size quota.
6. **Test the whole board.** Try shortcuts, inspect the player’s view,
   revise the biggest weakness and verify the saved result. Repeat after
   changing geometry, even when the change looks cosmetic.

### When a premise plays itself

Use the simplest strategy that succeeds to identify the missing decision.
The following examples stand on their own. Use only combinations supported
by the target ruleset.

| Easy strategy | Design experiment | What to test |
| --- | --- | --- |
| Loop around collecting every nearby chip | Mix one-use crossings with permanent shortcuts that cost keys. | Can the player preserve a route home while collecting the last chip? |
| Return to a central switch whenever blocked | Link two areas so each controls access in the other. | Must the player prepare one side before leaving it? Can the sides swap roles? |
| Grab the next item and enter the next room | Give several doors a common budget, or make an early pickup change later access. | Are there genuinely competing purchases? Does saving an item ever help? |
| Wait for every monster to pass | Let the player reverse traffic, park a monster on a button or redirect it with cargo. | Can a successful delivery obstruct the next return trip? |
| Alternate left/right and up/down through teleporters | Make a landing available only after a gate opens. | Can taking a key spoil a useful skip? Can the player tell which landing will be used? |
| Finish each vault independently | Share buttons between vaults, change pushing access with boots, then spend a reusable block on a bridge. | When must a button be released? Which block must remain available? |
| Follow the obvious ice route | Let one shot create the approach for another. Use different bridge materials where they affect turning. | Does filling the nearest pond first leave enough room for the last shot? |

Remove a proposed extra mechanic from a test copy and compare the strategies
that survive. Keep it when it changes a decision, provides a useful clue or
creates enjoyable execution. If the idea still plays itself, try a different
layout before adding another stage.

## Assess difficulty

Judge three dimensions separately.

- **Depth** — How far ahead must the player reason? What option must they
  protect now to solve a later problem?
- **Branching** — How many plausible plans have meaningfully different
  consequences? Several corridors leading to the same decision count once.
- **Purposeful length** — How long does the premise keep developing?
  Separate time spent solving from walking back or repeating known work.

A short puzzle can succeed through many coupled choices. A longer one can
teach a rule, vary it and combine earlier lessons. Avoid quotas for steps,
pushes, rooms, mechanics or solver states.

For a lookahead claim, give a tempting plan that makes early progress and
explain the later problem it creates. For a branching claim, identify
competing choices and their consequences. For a timing challenge, describe
the cue, safe window and recovery options. Difficulty can come from any of
these. An obscure engine quirk or an untelegraphed fatal choice is weak
evidence of planning depth.

### Try to win without thinking ahead

- Walk everywhere, follow a wall, loop greedily or chase the nearest
  available reward. Vary first moves, tie-breaking and pickup order.
- Sweep horizontal and vertical directions through a teleport or ice maze.
  Try the obvious circuit in both directions.
- Finish one room or block completely before touching the next. Push
  directly toward visible goals and reuse any spare stock.
- Leave switches in one state, reset them locally whenever needed, or
  ignore a supposedly essential key, boot, monster or machine.
- Replay the player’s reported shortcut. Compare the same strategy on the
  original and revised boards.

If a cheap strategy regularly skips the intended reasoning, redesign the
dependencies. Check what an automated strategy actually solved. A search
that plans dozens of synchronized moves to reach the “nearest” chip has
already done substantial work. Report the policy, limits and outcomes.
Failed random trials alone say little about difficulty.

Keep unexpected solutions that offer satisfying decisions. Revise any
claim that the intended route is mandatory.

## Test the rules and the connected board

Confirm unfamiliar interactions in the target engine with a small experiment,
a recording, documentation or source code. Pay particular attention to
collision order, inventory sharing, switches, cloning, monster movement,
forced movement and input timing. Recheck the interaction in the complete
level. A doorway outside a test chamber can supply a missing pushing side.

Use the relevant checks below.

- Can Chip hold a brown button temporarily? Could another monster or a
  spare block substitute for the intended machine?
- Can the player bypass a gate, socket, hazard or boot requirement, reach
  a reward early, retrieve committed stock or use an exit corridor as
  working space?
- Can the player enter a toggle room in either state? What happens when
  a wall closes under Chip, a block or a monster?
- Check thin walls on both sides of a move. Try legal flick pushes, where
  a block moves even though Chip cannot follow it into the vacated tile.
- Test occupied teleporters, blocked landings, fallback exits and reversal.
  Prefer ordinary reverse reading order where that is the convention.
  Verify the actual destination order and entry direction.
- Try moving pickups away from their clues. Inspect concealed items on
  dirt and terrain hidden by blocks, especially thin walls.
- Test early and late inputs, waiting between moves and recovery after
  a mistimed action. For random behavior, try different seeds.

Every key can be necessary while every affordable purchase is harmless.
Both switch states can be necessary while a nearby reset erases the need
to plan. Show what the player must decide beyond using each mechanic.

## Build and evaluate block puzzles

For compact Sokoban challenges, **use a generator or systematic layout
search**. Vary wall patterns, working space, starting positions and goals.
Reverse construction can supply solvable candidates. Solve forward from the
actual start to find simpler routes. Inspect and play the strongest layouts
before selecting one.

Look for competition over pushing sides, temporary parking, extraction order
and access after a goal is filled. In a six-block warehouse, for example,
try putting the nearest block into a corner goal immediately. Can the player
still stand behind the next block? For a second stage, test whether the
first stage changes the available stock or positioning.

If you claim the player must alternate between blocks, track physical block
identities. Walking between pushes of the same block leaves its pushing run
intact. Pushing a different block ends that run.

Try allowing one block arbitrary revisits while finishing every other block
in one uninterrupted run. Repeat with different choices of the reusable
block. A successful route disproves a claim that multiple blocks must be
revisited. Distinguish these observations carefully.

- Departing two goals could involve one block passing through both.
- Passing through a goal can look like temporary parking.
- Revisiting two blocks does not establish a need for two simultaneous
  parking spaces.

Use this analysis when interleaving is central to the design. Other good
block puzzles can depend on deduction, material choice or precise routing.

## Review fairness and presentation

Inspect the ordinary player view first, then an author view that exposes
hidden terrain, objects and connections. If the editor has no reveal mode,
trace the connections and covered tiles separately.

- **Visibility.** Check the start, every major decision and the return
  journey at the intended viewport size. Players need a way to infer
  offscreen effects. Give deliberate concealment a consistent clue.
- **Shared control.** Follow both characters through a winning run. Try
  falling out of step. Can they realign? Check whose inventory, switches
  and camera focus change on the same turn.
- **Mistakes.** Distinguish a visible resource commitment, an ordinary
  corner mistake, a recoverable experiment and an accidental softlock.
  A difficult puzzle can demand a restart. Make the cause legible and
  avoid punishing harmless exploration with long repeated setup.
- **Scenery.** Check exposed map edges and sightlines. Surround a compact
  puzzle with themed terrain where it improves the view. Separate scenery
  from play and avoid misleading rewards or controls. Verify that decorative
  actors cannot enter the puzzle or affect global switches, routing or
  timing. Recheck coordinates, connections and camera coverage after resizing.
- **Hints.** Put a short, thematic clue where the player can read it before
  committing. Check wrapping and visibility in the actual game. Keep routes,
  item lists and exact timing in author notes. Use familiar tile names when
  a rule needs explaining.

## Verify and revise

Play a winning route against the **final saved board** in the intended
engine. Save and replay the inputs where supported. Otherwise document a
reproducible walkthrough and the observed completion. Record alternate or
recovery routes when they support a design claim.

Distinguish what the evidence establishes.

| Evidence | What to report |
| --- | --- |
| Engine run | Board version, ruleset, route, outcome and relevant timing or seed |
| Exhaustive search | State representation, legal actions, pruning assumptions and the exact claim established within that model |
| Structural argument | The constraint, why it holds and which alternate approaches were checked |
| Inconclusive test | Missing information, search cutoff or untested behavior and what would settle it |

A winning run establishes one solution. Necessity, uniqueness, optimality
and freedom from softlocks require separate evidence. Investigate differences
between models and engine runs, especially opened locks, item collection,
trap release, input buffering and movement phases.

For each important weakness, identify a concrete location or route, explain
its effect, propose a change and name the test to repeat. Prioritize up to
three consequential improvements. After revising, rerun affected shortcuts
and verify the saved board again. If the engine is unavailable, state what
remains unverified and keep the verdict provisional.

## Create and deliver a batch

When delegation is available and permitted, assign one subagent per level
for multi-level creation or substantial redesign. Use waves if needed. Give
each the brief, this guide, its own board and a separate temporary workspace.
Each owns its alternative layouts, implementation, winning route, preview
inspection, shortcut tests, self-critique and revision. When working alone,
apply the same process separately to each board.

The lead coordinates variety and shared files. Compare decisions across the
set, independently challenge each submission and return weak designs for
revision. Two distinct themes can hide the same underlying puzzle.

Follow the destination’s packaging conventions. Preserve existing slots on
redesign, register additions in order and check that every level loads.
Keep exploratory tools, drafts and private solutions separate from public
artifacts. Avoid hand-maintained collection totals. If the set ships a
gallery, play links or an archive, rebuild them and verify that the exported
levels retain their mechanics, connections and camera behavior.

## Report the result

For creation, summarize the decisions, verification and remaining risks.
Keep spoilers out of player-facing summaries unless requested. For a batch,
highlight differences and exceptions. For a full critique, use these fields.

- **Verdict** — REWORK, PROMISING or ACCEPTED.
- **Identity** — What will the player remember?
- **Gameplay** — In one sentence, how does the central interaction develop?
- **Challenge** — Assess depth, branching and purposeful length.
- **Decisions** — Which plausible plans diverge, and why?
- **Findings** — Give concrete routes or counterexamples in priority order.
- **Revisions** — Recommend up to three changes and their acceptance checks.
- **Evidence** — State what ran, what was established and what remains open.

Use REWORK when a shortcut, unfair clue or weak premise undermines the
puzzle. Use PROMISING when the idea works but needs refinement or engine
verification. Reserve ACCEPTED for a memorable, fair, space-efficient
puzzle that meets its brief and has a verified win in the intended engine.

## Optional reference for ChipDX and Pocket Wonders

These conventions apply when targeting [ChipDX](https://github.com/CasualX/chipdx).
The [level design tropes](https://github.com/CasualX/chipdx/blob/master/notes/tropes.md)
offer more vocabulary. Check which features the target build supports.

- Inspect the classic 9×9 and wide 13×13 views. Use explicit hint line breaks
  and keep each line within 44 characters. Place the hint near the start,
  since a hint under Chip can stay hidden until the first move.
- For a fixed camera, target an anchor entity with one `camera_triggers`
  entry. Use `player_pos` with `[x, y]` for one tile or
  `[x, y, width, height]` for a rectangle measured from its top left.
  For a 15×15 board, `[0, 0, 15, 15]` covers every tile. Put local exceptions
  first. The first matching trigger with a valid target wins.
- Use [levelpreview](https://github.com/CasualX/chipdx/tree/master/code/scripts/levelpreview)
  for normal and `--reveal` views. Use
  [replaycheck](https://github.com/CasualX/chipdx/tree/master/code/scripts/replaycheck)
  with the levelset and recordings directories. Match `level_name` exactly
  to a unique title. Verify a passing match for each board. A skipped or
  missing replay can escape a successful exit code. Completion requires
  `GameOver(LevelComplete)`.
- [Pocket Wonders](https://github.com/CasualX/pocket-wonders) is an untimed,
  unlocked set for experienced players. Keep board JSON compact, store
  recordings separately and follow the set’s published build instructions.
  Check the playable export as well as the editable source.

For examples, browse the [Pocket Wonders gallery](https://casualx.github.io/pocket-wonders/).
*Lockstitch* couples reusable locks with one-use crossings. *Sandbar* uses
six blocks in a 7×6 work area. *The Signalman* makes freight compete for a
return route. *Four Winds* turns an early key pickup into a routing decision.
