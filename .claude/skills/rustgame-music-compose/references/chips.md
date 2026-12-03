# Classic sound chips, for reference

Summarised from `plans/claude/research/chiptune-composition.md`, which
gives sources and confidence for each fact. Use these as the limits we
imitate, not as hardware to emulate exactly.

| Chip | Voices | Notes |
|---|---|---|
| NES 2A03 | 2 pulse, triangle, noise, DPCM samples | Pulse duty 12.5/25/50/75 percent (75 sounds like 25); triangle has no volume control, so it is the bass; noise has a long hiss mode and a short buzz mode |
| Game Boy (DMG) | 2 pulse, wave (32 x 4-bit samples), noise | Wave channel volume 0, 100, 50 or 25 percent; envelopes tick at 64 Hz; stereo panning per channel |
| C64 SID | 3 voices | Each saw, triangle, variable pulse or noise with its own ADSR; ring modulation, sync, one multimode filter |
| AY-3-8910 / YM2149 | 3 square, 1 shared noise | One shared envelope, often ignored |
| SN76489 | 3 square (50 percent only), noise | 2 dB volume steps; white or periodic noise |
| YM2612 | 6 FM channels, 4 operators | Channel 6 can play PCM; a different, FM sound world |

## Classic channel roles

Pulse 1 lead, pulse 2 harmony or echo, triangle bass (and kick), noise
drums. In some classic engines effects took over pulse 1 and noise
during play while the triangle bass kept going.

## Frequency formulas

- NES pulse: f = 1 789 773 / (16 x (t + 1)); triangle: f = 1 789 773 /
  (32 x (t + 1)), so the triangle sounds an octave lower for the same t.
- Game Boy pulse: f = 131 072 / (2048 - x).
- Equal temperament: f = 440 x 2^((n - 69) / 12).

## Tracker conventions (for the vocabulary)

Patterns of rows per channel; an order list of patterns; jump (loop
point) and halt (end, for jingles) commands; effects for arpeggio,
pitch slides, portamento, vibrato, duty and volume.
