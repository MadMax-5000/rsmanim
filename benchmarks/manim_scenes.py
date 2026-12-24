"""Manim Community (Python) scenes equivalent to rsmanim's built-in scenes.

Used by ``run_bench.py``. Every scene mirrors the timings and shapes of the
Rust scene of the same name in ``src/scenes.rs``.
"""

import numpy as np
from manim import *


class Hello(Scene):
    """Mirror of ``rsmanim::scenes::hello``: create, fade in, transform, rotate, fade out."""

    def construct(self):
        circle = Circle(radius=1.5, color=BLUE, stroke_width=8)
        circle.set_fill(BLUE, opacity=0.15)
        self.play(Create(circle), run_time=1.2)

        square = Square(side_length=2.2, color=GOLD, stroke_width=6)
        self.play(FadeIn(square, shift=RIGHT * 0.6), run_time=0.8)

        hexagon = RegularPolygon(6, radius=1.6, color=GREEN, stroke_width=6)
        hexagon.set_fill(GREEN, opacity=0.25)
        self.play(Transform(circle, hexagon), run_time=1.4)

        self.play(Rotate(circle, TAU / 2), run_time=1.6)
        self.play(FadeOut(square), run_time=0.8)
        self.wait(0.4)


class Graph(Scene):
    """Mirror of ``rsmanim::scenes::graph``: axes, ticks, sine and parabola plots."""

    def construct(self):
        axes = Axes(
            x_range=[-4, 4, 1],
            y_range=[-2, 2, 1],
            x_length=10.0,
            y_length=4.6,
            axis_config={"stroke_width": 3, "color": WHITE},
        )
        self.play(Create(axes), run_time=1.0)
        self.wait(0.4)

        sine = axes.plot(lambda x: np.sin(x), x_range=[-4, 4], color=BLUE_C, stroke_width=6)
        self.play(Create(sine), run_time=1.6)

        parabola = axes.plot(
            lambda x: x * x / 4 - 1.5, x_range=[-2.4, 2.4], color=YELLOW, stroke_width=6
        )
        self.play(Create(parabola), run_time=1.4)
        self.wait(0.5)


class Orbit(Scene):
    """Mirror of ``rsmanim::scenes::orbit``: sun, ring and three rotating planets."""

    def construct(self):
        radius = 2.2
        ring = Circle(radius=radius, color=GRAY, stroke_width=2.0)
        sun = Dot(ORIGIN, radius=0.35, color=YELLOW)
        self.play(FadeIn(ring), FadeIn(sun), run_time=0.6)

        colors = [BLUE_C, GREEN, RED]
        planets = VGroup(
            *[
                Circle(radius=0.32, color=color, stroke_width=4.0)
                .set_fill(color, opacity=0.95)
                .move_to(radius * np.array([np.cos(TAU * i / 3), np.sin(TAU * i / 3), 0.0]))
                for i, color in enumerate(colors)
            ]
        )
        self.play(FadeIn(planets), run_time=0.8)
        self.play(
            Rotate(planets[0], TAU / 2, about_point=ORIGIN),
            Rotate(planets[1], -TAU / 3, about_point=ORIGIN),
            Rotate(planets[2], TAU / 4, about_point=ORIGIN),
            run_time=3.0,
        )
        self.wait(0.4)


class SquareToCircle(Scene):
    """Mirror of ``rsmanim::scenes::square_to_circle`` (Manim's README example)."""

    def construct(self):
        circle = Circle(radius=1.5)
        circle.set_fill(PINK, opacity=0.5)
        square = Square(side_length=3.0, color=BLUE_C)
        square.rotate(-3 * TAU / 8)
        self.play(Create(square), run_time=1.0)
        self.play(Transform(square, circle), run_time=1.5)
        self.play(FadeOut(square), run_time=1.0)
