---
title: "Moon"
date: 2025-11-10 20:53:01
last-modified: 2025/12/13 13:07:07
tags:
- Moon
- Javascript
---

# Moon phase website

This is a small website that shows a picture of the moon in its current phase.

It uses a very rough calculation to determine the moon phase, and will likely get less accurate over time. This is because it assumes that a singe moon cycle always takes the same amount of time, when actually there is some variation.

It uses the average time to complete one phase, and uses a known point in time with a known phase, to calculate the current phase.

It then uses tow images of the moon (on unlit, one lit) and uses an SVG mask caulcated in javascript to show the correct amount of the lit moon.

Note that this moon should be displayed as it would be seen in the northern hemisphere (if I did everything correctly).

It also includes a slider that lets you change the moon phase that is currently shown (this was added more for debug purposes so I could confirm the correct image is shown for each phase).

The site can be seen at [https://brstrutt.github.io/MoonPhase/](https://brstrutt.github.io/MoonPhase/)

![moon phase website screenshot](/PersonalWebsiteV3/assets/images/pages/projects/sites/moon/screenshot.png)
