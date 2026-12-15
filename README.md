<h1 align="center">Prism Live Studio - Multi-Platform Streaming and Recording App for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0a7ea4?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Prism Live Studio - live streaming, scene compositing, chat overlay, broadcast recording</i></p>

<p align="center"><img src="./assets/cover.png" alt="Prism Live Studio on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Setup Assistant</h2>

<p align="center">
  <a href="https://moonteam58.github.io/prism-live-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-platform output presets so a single broadcast can encode 1080p60 to one destination and 720p30 to another without duplicating scenes.
* Fixed an audio drift issue that appeared after roughly 90 minutes of continuous recording in MKV and MP4 containers.
* Improved scene transitions by moving compositing to a separate GPU thread, reducing dropped frames on four-layer sources.
* Added a chat overlay filter that pins moderation actions, bans and slow mode, above the message list.
* Removed the legacy DirectShow capture backend, leaving the Media Foundation and screen-capture paths as the supported input routes.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Per-platform output presets, chat moderation overlay, GPU compositing thread |
| 2026.1 | 2026-01-20 | Audio drift fix, new transition pipeline, MKV recovery on crash |
| 2025.4 | 2025-11-06 | Multi-scene hotkeys, browser source scaling fix, NVIDIA encoder update |
| 2025.3 | 2025-09-24 | Recording profiles, replay buffer duration setting, UI density tweak |
| 2025.2 | 2025-08-12 | Destination reordering, bitrate presets, crash on stream key paste |

## Core features

* Composite multiple scenes from webcams, display capture, image slideshows, and color or media layers.
* Broadcast the same scene tree to several streaming destinations at once with independent bitrate and resolution settings.
* Draw chat overlays on a dedicated layer, with optional per-platform filtering so only one service appears in a recording.
* Record locally in MP4, MKV, and MOV while streaming simultaneously, with a replay buffer for short clip captures.
* Route audio through per-source volume, mute, monitor, and noise suppression controls in the audio mixer.
* Apply transitions between scenes, including cut, fade, and a custom transition duration in milliseconds.
* Bind scene switches, source visibility, and mixer actions to global hotkeys that work while the app is unfocused.
* Save and reload scene collections as portable profiles for moving a layout between machines.

## Migration from previous versions

Version 2026.2 drops the legacy DirectShow capture backend. Any scene still pointing at a DirectShow camera or capture card will show as unavailable until it is recreated with the Media Foundation source. Scene collection files from 2025.x load normally, but transition entries that referenced the old pipeline reset to cut transitions. The default recording container also changed from MP4 to MKV, since MKV survives an unexpected shutdown and can be remuxed to MP4 from the recording library.

Before installing, open Settings, then Profiles, and export each scene collection to a `.prismprof` file to a folder outside the application directory. Install 2026.2 over the existing copy, keep the old profile export available, and use Import Profile to bring each collection across once. Recordings and clips from earlier versions are not moved, so point the recording library path at the old folder if you want them listed. If you skip the install over the top and use a clean folder, copy the exported profiles and the `recordings.config` file into the new location.

## FAQ

### Can I stream to more than one destination with different resolutions?

Yes. Each destination has its own output preset, so one scene can go out as 1080p60 to one service and 720p30 to another. The encoder works from the composited scene, then scales per destination rather than re-rendering the scene for each one.

### Why does my recording end up as an MKV file?
​
MKV is the default container in 2026.2 because it stays readable if the app or the machine stops unexpectedly. Open the recording library, select the file, and use Remux to MP4 to produce a standard MP4 without re-encoding.

### Do chat overlays from different platforms share one message queue?

They do not. Each connected chat service gets its own layer and its own moderation filter, which keeps per-service bans and slow mode from affecting other services. You can stack or separate those layers inside a scene as needed.
​
### Are scene collections portable between two Windows machines?

Scene collections export to a `.prismprof` file that includes sources, filters, and transition settings. Machine-specific items such as camera device IDs and file paths do not carry over, so those sources need to be reselected after import on the second machine.

## Notes

Prism Live Studio is a product of its respective vendor, and Windows is a trademark of Microsoft Corporation. Version numbers, dates, and features listed here describe the Windows release line and are subject to change by the publisher. No third-party trademarks are claimed by this page.

<!-- m:4ab39771f7 -->

