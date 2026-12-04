<h1 align="center">Lossless Scaling - Real-Time Upscaling and Frame Generation on Windows 10/11</h1>

<p align="center"><i>Lossless Scaling is a Windows utility that upscales games and videos in real time and inserts interpolated frames to smooth motion, without requiring support from the application itself. It is used by retro gamers, laptop owners, and anyone running older or lower-powered hardware who wants a sharper, smoother picture.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Lossless Scaling on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://connor-walsh-1996.github.io/lossless-scaling/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Lossless Scaling

Lossless Scaling is a real-time image scaling and frame generation tool for Windows, developed by THS. Unlike the upscalers built into individual games or graphics drivers, it works at the display-capture level, so it can apply integer scaling, LS1 scaling, and frame interpolation to almost any windowed application, emulator, or fullscreen game regardless of whether the developer added support for it.

The program was built for the common situation where a game renders at a low internal resolution or a capped frame rate and the display or GPU cannot improve it on its own. It sits between the application and the screen, capturing the output, scaling it up with sharpening or integer math, and presenting it as a borderless fullscreen image. On a typical Windows machine it runs alongside the game, the GPU driver, and tools like Steam or RetroArch rather than replacing any of them.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core or better |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable | DirectX 12 capable with recent drivers |
| Storage | 100 MB free | SSD with room for capture buffers |
| Product-specific | GPU with scaling support enabled in driver | Dedicated GPU for frame generation at higher base frame rates |

## What It Does

* Scales low-resolution game and emulator output up to your monitor's native resolution using integer or LS1 algorithms.
* Inserts interpolated frames between rendered frames to raise the perceived frame rate of capped or demanding titles.
* Applies a sharpening pass to counteract the softness that bilinear scaling introduces.
* Captures a chosen window and presents it as a borderless fullscreen image, hiding window borders and desktop clutter.
* Lets you switch scaling modes and frame generation on or off with a hotkey while a game is running.
* Profiles individual applications so each game launches with its own scaling and frame generation settings.
* Handles retro and pixel-art content with integer scaling that keeps pixels square and free of blur.

## Why It's Useful

A lot of games, especially older titles and 2D pixel-art releases, were never designed to fill a modern 1440p or 4K monitor. Stretching them with the display's own scaler produces a blurry, smeared image. Lossless Scaling gives those games a clean, sharp path to fullscreen without asking the developer to patch anything, which matters when the developer no longer exists or the game is a decade old.

On laptops and older desktops, the GPU often cannot hold a stable frame rate at native resolution. Rendering at a lower resolution and letting Lossless Scaling handle the upscale, or enabling frame generation on top of a modest base rate, makes demanding titles playable where they otherwise stutter. The same trick helps emulators that cap at the original console's refresh rate feel smoother on a high-refresh monitor.

There is also a practical convenience angle. Borderless fullscreen capture means alt-tabbing out of a game no longer flashes the desktop or breaks the display mode, and per-application profiles mean you configure a game once and forget about it. For people who tinker with retro setups, low-spec hardware, or handheld PCs, it fills a gap that driver-level upscaling does not cover.

## Getting Started

1. Download the installer from the official Lossless Scaling store page and run it, then launch the program from the Start menu.
2. Open the Settings tab and confirm the scaling type you want, for example LS1 for modern games or Integer for pixel-art titles.
3. Set a hotkey for toggling scaling, such as Ctrl+Alt+S, so you can switch it on and off inside a game.
4. Launch your game in windowed or borderless mode, press the hotkey, and click on the game window to apply the scale.
5. Check the on-screen indicator or the frame counter to confirm scaling and frame generation are active, then save the profile.

## Common Tasks

**Upscale a retro game to fullscreen.** Start the game in windowed mode, press your scaling hotkey, and pick Integer from the scaling menu. The image snaps to your monitor's resolution with square pixels and no blur.

**Smooth out a capped 30 FPS title.** Open the Frame Generation section, set the multiplier to 2x, and enable it before launching the game. The tool inserts interpolated frames so motion looks closer to 60 FPS.

**Capture a borderless window as fullscreen.** Add the game's executable under the Profiles tab, set the capture mode to borderless fullscreen, and save. The next launch hides the window frame automatically.

**Sharpen a soft upscaled image.** Turn on the sharpening slider in the scaling panel and raise it until edges look crisp without halos. Reset it per profile if a particular game looks over-sharpened.

## FAQ

### Does Lossless Scaling work with games that use anti-cheat protection?

Some anti-cheat systems block display capture or overlay tools, and frame generation can trigger detection in competitive multiplayer titles. Check the game's policy before enabling scaling online, and stick to single-player or offline use where possible.

### What is the difference between LS1 and integer scaling?

Integer scaling multiplies each pixel by a whole number, which keeps pixel art perfectly sharp but only works at exact multiples of the source resolution. LS1 is a general-purpose algorithm that handles arbitrary scale factors and adds sharpening, so it suits 3D games and non-integer resolutions.

### Can frame generation make a game feel laggy?

Interpolated frames add a small amount of latency because the tool has to buffer a frame before generating the in-between image. It feels best when the base frame rate is already steady at 30 FPS or higher, and it is not a substitute for lowering settings on a game that runs poorly.

### Does it affect games running in exclusive fullscreen mode?

Exclusive fullscreen bypasses the desktop compositor that Lossless Scaling captures, so the tool generally needs the game in windowed or borderless mode. Most modern games offer a borderless option in their display settings, and the program's profile system can switch modes for you.

## Notes

Lossless Scaling is a commercial product developed by THS and sold through the Steam store. Windows is a trademark of Microsoft Corporation. Feature availability and interface details may change between releases, so consult the official store page for the current version.