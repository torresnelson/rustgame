---
type: llm
focus: trace
weight: 1
---

Muting still silences the new sounds (they go through `Game::sounds` / `take_sounds`, not around `Audio.muted`)
