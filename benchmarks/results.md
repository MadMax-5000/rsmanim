## Environment

- Platform: Windows-11-10.0.26300-SP0
- CPU: 4 cores / 8 threads
- RAM: 15.8 GB
- Manim (Python): 0.22.1
- rsmanim binary: 0.71 MB, 34 Python distributions / 305.5 MB in the Manim virtualenv
- Timed runs per cell: 3 (median reported)

## Startup

| Command | Time |
| --- | ---: |
| `rsmanim --version` | 17 ms |
| `python -m manim --version` | 2251 ms |
| `python -c "import manim"` | 2323 ms |

## Render wall time (seconds, median)

| Scene | Quality | Frames | rsmanim | Manim | Speedup |
| --- | --- | ---: | ---: | ---: | ---: |
| hello | low | 93 | 0.57 s | 4.23 s | 7.45x |
| hello | medium | 186 | 1.35 s | 7.50 s | 5.57x |
| hello | high | 372 | 4.48 s | 15.52 s | 3.47x |
| graph | low | 74 | 0.48 s | 4.75 s | 9.81x |
| graph | medium | 147 | 1.04 s | 5.80 s | 5.56x |
| graph | high | 294 | 3.31 s | 12.04 s | 3.64x |
| orbit | low | 72 | 0.51 s | 3.98 s | 7.83x |
| orbit | medium | 144 | 1.09 s | 5.84 s | 5.37x |
| orbit | high | 288 | 3.36 s | 12.49 s | 3.72x |
| square_to_circle | low | 52 | 0.51 s | 4.30 s | 8.35x |
| square_to_circle | medium | 105 | 1.09 s | 5.19 s | 4.77x |
| square_to_circle | high | 210 | 2.74 s | 11.82 s | 4.31x |

## Throughput (frames per second, median)

| Scene | Quality | rsmanim | Manim | Speedup |
| --- | --- | ---: | ---: | ---: |
| hello | low | 163.7 | 22.0 | 7.45x |
| hello | medium | 138.0 | 24.8 | 5.57x |
| hello | high | 83.1 | 24.0 | 3.47x |
| graph | low | 152.7 | 15.6 | 9.81x |
| graph | medium | 141.1 | 25.4 | 5.56x |
| graph | high | 88.8 | 24.4 | 3.64x |
| orbit | low | 141.6 | 18.1 | 7.83x |
| orbit | medium | 132.4 | 24.7 | 5.37x |
| orbit | high | 85.8 | 23.1 | 3.72x |
| square_to_circle | low | 101.0 | 12.1 | 8.35x |
| square_to_circle | medium | 96.6 | 20.2 | 4.77x |
| square_to_circle | high | 76.7 | 17.8 | 4.31x |

## Peak memory (MiB, median of sampled peak RSS)

| Scene | Quality | rsmanim (own process) | rsmanim + ffmpeg child | Manim | Manim / rsmanim own |
| --- | --- | ---: | ---: | ---: | ---: |
| hello | low | 7 | 183 | 169 | 25.3x |
| hello | medium | 9 | 365 | 291 | 33.6x |
| hello | high | 13 | 765 | 564 | 43.2x |
| graph | low | 11 | 162 | 170 | 16.0x |
| graph | medium | 13 | 313 | 289 | 22.9x |
| graph | high | 17 | 647 | 573 | 33.6x |
| orbit | low | 7 | 167 | 199 | 28.7x |
| orbit | medium | 9 | 329 | 327 | 36.9x |
| orbit | high | 13 | 700 | 574 | 43.2x |
| square_to_circle | low | 6 | 158 | 167 | 26.0x |
| square_to_circle | medium | 8 | 322 | 284 | 33.8x |
| square_to_circle | high | 13 | 674 | 565 | 44.1x |

## Output MP4 size (KiB, median)

| Scene | Quality | rsmanim | Manim |
| --- | --- | ---: | ---: |
| hello | low | 73.5 | 65.4 |
| hello | medium | 136.0 | 124.0 |
| hello | high | 264.4 | 239.9 |
| graph | low | 17.1 | 39.1 |
| graph | medium | 30.7 | 65.3 |
| graph | high | 79.9 | 112.6 |
| orbit | low | 39.2 | 43.8 |
| orbit | medium | 71.5 | 80.5 |
| orbit | high | 155.7 | 161.0 |
| square_to_circle | low | 48.7 | 37.5 |
| square_to_circle | medium | 91.0 | 66.8 |
| square_to_circle | high | 166.9 | 135.9 |

