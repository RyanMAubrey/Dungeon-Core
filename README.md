<h1 align="center">Dungeon Core</h1>

<p align="center">
  <strong>A Dwarf Fortress-inspired dungeon-management roguelike where every creature actually thinks.</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-orange" alt="Rust"/>
  <img src="https://img.shields.io/badge/ECS-bevy__ecs%200.18-9feaf9" alt="bevy_ecs"/>
  <img src="https://img.shields.io/badge/TUI-ratatui%200.30-blueviolet" alt="ratatui"/>
  <img src="https://img.shields.io/badge/AI-Ollama%20%2B%20CWM-green" alt="AI"/>
  <img src="https://img.shields.io/badge/License-MIT-yellow" alt="License"/>
</p>

---

Dungeon Core is a terminal-based dungeon-management game written in Rust. The player **is** the dungeon — carving rooms, summoning creatures, and defending the throne against waves of autonomous AI adventurers. The distinguishing feature is that every creature in the dungeon possesses genuine cognition powered by a hybrid AI stack: **deterministic systems for speed, LLMs for depth, and Code World Models for predictive planning**. Rendering happens entirely in the terminal via ratatui — every cycle saved on graphics is spent on deeper simulation.

---

## Table of Contents

- [Design Pillars](#design-pillars)
- [AI Architecture](#ai-architecture)
- [The Imagination Engine](#the-imagination-engine)
- [Memory & Cognition](#memory--cognition)
- [Tech Stack](#tech-stack)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
- [Roadmap](#roadmap)
- [References](#references)
- [License](#license)

---

## Design Pillars

| Pillar | Description |
|:--|:--|
| **Emergent Over Scripted** | No hand-authored story arcs. Narrative emerges from interacting systems — creature personalities, faction politics, resource scarcity, and player decisions. Every playthrough writes its own story. |
| **Simulation Depth Over Visual Fidelity** | Terminal rendering is intentional. The aesthetic — colored Unicode glyphs on a dark terminal — is authentic to the genre, and the cycles saved go straight into deeper simulation. |
| **AI As Core Mechanic** | Creature intelligence is not decoration. A clever goblin that flanks adventurers is mechanically superior to a strong one that charges head-on. Bad decisions cost you the run. |
| **Information Asymmetry** | The player sees only the dungeon interior. The outside world is known only through scout reports, captured adventurers, and inference. Intelligence-gathering becomes a real strategic axis. |
| **Composable Complexity** | No fixed creature classes. Creatures are bags of traits composed at summon time and evolved through environmental exposure. Simple rules interacting produce complex behavior. |

---

## AI Architecture

The cardinal rule: **LLMs enhance intelligence, they do not replace deterministic systems.** ~95% of creature decisions are made by behavior trees and Utility AI at tick speed. The LLM fires asynchronously for the remaining 5% — where creativity, personality, and novel reasoning matter.

```
┌────────────────────────────────────────────────────────────────┐
│                      TIER 1 — REACTIVE                         │
│                    Every tick (~100ms)                         │
│                                                                │
│   Behavior Trees  +  Utility AI  +  Dijkstra Maps              │
│        │                  │                  │                 │
│        ▼                  ▼                  ▼                 │
│   Move, attack,    Score goals by     Pathfind, flee,          │
│   eat, flee        need + personality  goal-seek               │
└────────────────────────────────────────────────────────────────┘
                              │
                              │ LLM Decision Node
                              ▼
┌────────────────────────────────────────────────────────────────┐
│                      TIER 2 — TACTICAL                         │
│                  Every 5–30s per NPC, async                    │
│                                                                │
│       Llama 3.2 3B (Ollama)  →  JSON action + reasoning        │
│       Personality + memories + situation → creative choice     │
└────────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌────────────────────────────────────────────────────────────────┐
│                     TIER 3 — STRATEGIC                         │
│                 Every 30–60s, batched, async                   │
│                                                                │
│       Mistral 7B (Ollama)  →  Faction-level reasoning,         │
│       multi-creature plans, narrative summaries                │
└────────────────────────────────────────────────────────────────┘
```

### Key Design Decisions

- **Async LLM, never blocking.** A `tokio` decision queue bridges the synchronous ECS tick and async Ollama calls. Creatures continue executing their last valid plan while waiting on a response. If Ollama is offline, the game runs identically on pure BT + Utility AI — LLMs are the depth layer, not the dependency.
- **Dijkstra maps for fleet-of-foot AI.** A single distance field handles pathfinding, fleeing (multiply by -1.2), and goal-seeking simultaneously. Fifty creatures can "roll downhill" toward goals with zero per-creature pathfinding cost.
- **Semantic caching.** Similar situations reuse responses, cutting LLM call volume by 60–80%. Combined with batch prompting (3–5 creatures per prompt), the LLM budget stays small.
- **Model tiering.** A 3B model handles tactical decisions (sub-second latency); a 7B model handles strategic and narrative. Trivial decisions never touch the LLM at all.

---

## The Imagination Engine

This is the project's secret weapon and the practical application of **Code World Model** research. Instead of training a neural world model, we use the game's own simulation as the world model.

```
┌──────────────────┐       ┌──────────────────┐
│  Real Game State │──────▶│ Local Snapshot   │  Clone ~2-4 KB region
└──────────────────┘       │ (room + entities)│  around the creature
                           └─────────┬────────┘
                                     │
                       ┌─────────────┴─────────────┐
                       ▼             ▼             ▼
                  ┌────────┐    ┌────────┐    ┌────────┐
                  │ Patrol │    │ Hold   │    │ Retreat│   Branch on each
                  │ route A│    │ position│   │        │   candidate action
                  └────┬───┘    └────┬───┘    └────┬───┘
                       │             │             │
                       ▼             ▼             ▼
                  Forward-sim 5–10 ticks using real game logic
                       │             │             │
                       ▼             ▼             ▼
                  ┌────────────────────────────────────┐
                  │  Score outcomes: alive? allies     │
                  │  preserved? enemies defeated?      │
                  └─────────────────┬──────────────────┘
                                    ▼
                            Pick best action
```

**Performance:** A snapshot clone is a sub-microsecond memcpy. Ten simplified tick steps run in ~5–20µs in release mode. Evaluating 5 candidate actions for one creature: under 100µs. Running this for 50 creatures per second costs less than 5ms — a rounding error on the 100ms tick budget.

> The Code World Model insight: **your game simulation IS the world model.** You don't need a neural network to predict state transitions because you already have a perfect simulator. The LLM's role is generating the evaluation function (what does the creature value?) and the candidate action set (what does it consider?), while raw simulation handles playing those actions forward.

---

## Memory & Cognition

Adapted from the Stanford **Generative Agents** architecture (Park et al., 2023). Each creature maintains a memory stream of timestamped observations, a reflection layer for higher-level abstractions, and a retrieval system that selects relevant memories for LLM prompt context.

| Layer | Description |
|:--|:--|
| **Memory Stream** | Timestamped observations: combat events, social interactions, environmental exposure. Each entry has importance, emotional valence, and a precomputed embedding for semantic retrieval. |
| **Retrieval Scoring** | Top-K memories are selected by a composite score: `recency * 1.0 + importance * 1.0 + relevance * 2.0`. Recency uses exponential decay; relevance uses cosine similarity against a query embedding. |
| **Reflection** | When importance accumulates, an LLM call produces a higher-level insight ("The eastern entrance is dangerous and poorly defended") that gets stored back into the stream as a new memory. |
| **Personality Modulation** | Five float axes — bravery, sociability, loyalty, curiosity, aggression — modulate Utility AI scores. A brave creature scores `attack` higher; a cowardly one scores `flee` higher at lower thresholds. |

The result: a creature that loses a fight in the east hall, retreats, and is later assigned back to the east hall will *remember*, *resent*, and *behave differently* the second time.

---

## Tech Stack

| Layer | Technology | Rationale |
|:--|:--|:--|
| **Language** | Rust 2024 | Zero-cost abstractions, fearless concurrency, native performance for high entity counts. |
| **ECS** | [`bevy_ecs`](https://docs.rs/bevy_ecs) 0.18 | Archetypal storage, parallel system scheduling, change detection. Used standalone (not the full Bevy engine). |
| **Rendering** | [`ratatui`](https://ratatui.rs) 0.30 + [`crossterm`](https://docs.rs/crossterm) 0.27 | Immediate-mode terminal UI. Diff-based rendering means only changed cells emit escape sequences. |
| **Async Runtime** | `tokio` *(planned)* | Multi-threaded executor for non-blocking LLM I/O. |
| **HTTP** | `reqwest` *(planned)* | Async client for the Ollama REST API. |
| **Serialization** | `serde` + `serde_json` (`bincode` planned) | Save/load via JSON now; binary format for production saves. |
| **LLM Server** | [Ollama](https://ollama.com) *(planned)* | Local inference. No cloud, no API keys, no per-token cost. |
| **LLM Models** | Llama 3.2 3B (tactical) + Mistral 7B (strategic) *(planned)* | Tier the compute to the decision. |
| **Embeddings** | `fastembed-rs` *(planned)* | Local vector embeddings for memory retrieval. |

---

## Project Structure

```
dungeon-core/
├── Cargo.toml                    # Workspace root
├── crates/
│   ├── dcore/                    # Pure simulation core
│   │   └── src/
│   │       ├── components.rs     # ECS components: Position, Stats, Needs, ...
│   │       ├── resources.rs      # Global state: GameClock, TileMap, Mana
│   │       ├── systems.rs        # Tick systems: movement, combat, needs
│   │       ├── models.rs         # Shared data types
│   │       └── lib.rs
│   │
│   └── app/                      # Binary: rendering, I/O, orchestration
│       └── src/
│           ├── main.rs           # Entry point, main loop
│           ├── render.rs         # ratatui widgets and draw logic
│           ├── save.rs           # Serialization to/from disk
│           └── helper.rs
│
└── (planned)
    ├── crates/ai/                # Behavior trees, Utility AI, LLM client
    ├── crates/sim/               # Extracted tick orchestration
    ├── assets/
    │   ├── creatures.ron         # Base forms and trait pools
    │   ├── traits.ron            # Trait definitions
    │   ├── rooms.ron             # Room types and costs
    │   └── prompts/              # LLM prompt templates
    └── tests/
```

---

## Getting Started

### Prerequisites

- **Rust** 1.80+ (2024 edition)
- A terminal that supports Unicode and 256-color (most modern terminals)
- *(Future)* [Ollama](https://ollama.com) running locally with `llama3.2:3b` and `mistral:7b` pulled — optional; the game runs without it

### Build & Run

```bash
git clone git@github.com:RyanMAubrey/Dungeon-Core.git
cd Dungeon-Core
cargo run --release -p app
```

Release mode is strongly recommended — debug builds run the simulation 10–50× slower.

---

## Roadmap

The build plan is structured in seven phases. Each phase ends with a testable milestone. Critically, **the game must be fun by Phase 3 with zero LLM dependency** — LLM intelligence is the depth layer, not the foundation.

| Phase | Weeks | Focus | Milestone |
|:--|:--|:--|:--|
| **1. Foundation** | 1–3 | Cargo workspace, ECS, terminal rendering, FOV, tile map, dig/build interactions | A terminal window showing a dungeon with FOV. Player can dig rooms and watch mana change. |
| **2. Creatures & Summoning** | 4–6 | Entity spawning, trait composition, movement, behavior trees, needs, loyalty | Creatures roam, eat, sleep, and have visible needs. The player summons and assigns. |
| **3. Combat & Core Loop** | 7–9 | Adventurer parties, combat, death, wave system, save/load | **Playable game.** Build, summon, defend, survive. No LLM yet. Validation point. |
| **4. AI Depth** | 10–12 | Utility AI scoring, GOAP planning, **Imagination Engine** | Creatures are visibly smart — personality-driven, multi-step plans, imagination-guided. Still deterministic. |
| **5. LLM Integration** | 13–15 | Ollama client, async decision queue, prompt engineering, **memory stream + reflection** | LLM-powered personality. Creatures remember, reflect, generate emergent narrative. |
| **6. Living World** | 16–18 | Faction simulation, evolution system, social dynamics, betrayal | The outside sends varied threats. Creatures evolve, form bonds, defect. The dungeon feels alive. |
| **7. Polish & Content** | 19–20 | Balance, content expansion, performance pass, documentation | Release-quality. Single binary + Ollama. Hours of emergent stories per session. |

### Future Directions

- **Code World Model code generation.** Use LLMs at *development time* to synthesize Rust simulation rules (faction negotiation, evolution triggers, response curves), then compile and ship. The WorldCoder pattern: LLM builds the simulation, doesn't run as it.
- **Replay & determinism.** Seedable RNG (`rand_chacha`) plus event-sourced ECS state for full deterministic replay — debugging emergent stories by rewinding to interesting moments.
- **Mod-friendly data layer.** All creature stats, traits, rooms, and prompt templates live in `.ron` files loaded at runtime. Players can author their own content without recompiling.
- **Headless simulation mode.** Run the engine without ratatui for AI experimentation, batch playtesting, or training data generation.

---

## References

The architecture draws on a small set of papers and projects worth reading:

- **[Generative Agents: Interactive Simulacra of Human Behavior](https://arxiv.org/abs/2304.03442)** — Park et al., 2023. The memory/reflection/planning architecture this project's cognition system is built on.
- **[WorldCoder: Building World Models by Writing Code](https://arxiv.org/abs/2402.12275)** — Tang et al., NeurIPS 2024. The Code World Model pattern: LLMs synthesize simulation code rather than running as the simulation.
- **[DreamerV3: Mastering Diverse Domains through World Models](https://www.nature.com/articles/s41586-025-08744-2)** — Hafner et al., Nature 2025. The concept of "imagined trajectories" applied to RL.
- **[The Incredible Power of Dijkstra Maps](http://www.roguebasin.com/index.php/The_Incredible_Power_of_Dijkstra_Maps)** — RogueBasin. Essential reading for roguelike AI.
- **[a16z-infra/ai-town](https://github.com/a16z-infra/ai-town)** — Reference implementation of Generative Agents in a game.

---

## License

MIT — see [LICENSE](LICENSE).

Copyright (c) 2026 Ryan Aubrey.
