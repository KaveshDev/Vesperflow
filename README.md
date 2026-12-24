<div style="display: flex; gap: 1rem; align-items: center;">
  <img src="assets/metrowave-icon.png" alt="VesperFlow app icon" width="160" height="160" />
  <div>
    <h1>VesperFlow</h1>
    <h3>A fast, low-memory YouTube Music client for Windows and Android, powered by Rust</h3>
    <p>
      <a href="https://github.com/KaveshDev/Vesperflow/releases"><img src="https://img.shields.io/github/v/release/KaveshDev/Vesperflow?style=for-the-badge&labelColor=0d1117" alt="Latest release" /></a>
      <a href="https://github.com/KaveshDev/Vesperflow"><img src="https://img.shields.io/badge/LICENSE-GPL--3.0-ea580c?style=for-the-badge&labelColor=0d1117" alt="License" /></a>
      <a href="https://github.com/KaveshDev/Vesperflow/releases"><img src="https://img.shields.io/github/downloads/KaveshDev/Vesperflow/total?style=for-the-badge&labelColor=0d1117" alt="Downloads" /></a>
    </p>
  </div>
</div>

<br>

> [!WARNING]
> <details>
>   <summary>The use of VesperFlow to access YouTube Music may violate YouTube's Terms of Service.</summary>
>   <p>You use VesperFlow at your own risk. You are solely responsible for any consequences. VesperFlow's contributors are not liable for damages, claims, or actions against your account.</p>
> </details>
>
> YouTube Music is region-restricted. If the service is unavailable in your region, you may need a [VPN or proxy in a supported region](https://one.one.one.one/) to use the app. [Changing your DNS](https://developers.cloudflare.com/1.1.1.1/setup/) can bypass some blocks.

<div align="center">

<h2>Android Screenshots</h2>

<img src="assets/screenshots/android_home.jpg" alt="Home screen" width="23%" />
<img src="assets/screenshots/android_library.jpg" alt="Library screen" width="23%" />
<img src="assets/screenshots/android_player.jpg" alt="Player screen" width="23%" />
<img src="assets/screenshots/android_lyrics.jpg" alt="Lyrics screen" width="23%" />

</div>

<div align="center">
  <h2>Features</h2>
</div>

- YouTube Music playback with or without signing in
- Direct HTTP `206` Opus streaming on Windows with fast startup, instant forward/backward Range seeking, and no 60s cutoff
- Low resource footprint on Windows (~196 MB RAM, ~0% idle CPU with `wgpu`)
- Material 3 Expressive design (floating navigation bar, pill mini-player, full player with artwork-tinted gradients)
- Synchronized lyrics (LRC, TTML, MLX) with heard-frame clock sync, word-by-word bubble animation, romanization, translation, and manual offset controls
- Gapless auto-advancing radio queues (`RDAMVM`) tailored to your listening mood
- One-click Spotlight search overlay that prioritizes official songs
- First-launch personalization wizard (country/region, favorite songs & artists, preferred genres/vibes)
- Content filters to hide podcasts, episodes, and non-music clutter by default
- Song recognition screen with microphone capture
- Offline downloads (chunked HTTP downloads) with one-tap export to `Music/VesperFlow/`
- 12-band parametric equalizer, AutoEq headphone database, audio normalization, and silence skipping
- Multiple themes: AMOLED Black, Dark Slate, Light, System, Material You, Album-Art Dynamic colors, and accent presets
- SponsorBlock auto-skip, Discord Rich Presence, Last.fm & ListenBrainz scrobbling, Listen Together, and casting support

<br>

<div align="center">

<h2>Download now</h2>

<h3>Android</h3>
<p><sub>Android 8+ (arm64-v8a)</sub></p>
<p>
  <a href="https://github.com/KaveshDev/Vesperflow/releases/latest"><img src="https://img.shields.io/badge/Android-APK-3DDC84?style=for-the-badge&logo=android&logoColor=white&labelColor=0d1117" alt="Download Android APK" /></a>
</p>

<h3>Windows</h3>
<p><sub>Windows 10/11 (x64) · <code>VesperFlow-v3.0.0.exe</code> / <code>VesperFlow-Setup-3.0.0.exe</code></sub></p>
<p>
  <a href="https://github.com/KaveshDev/Vesperflow/releases/latest"><img src="https://img.shields.io/badge/Windows-EXE%20%2F%20Setup-0078D6?style=for-the-badge&logo=windows&logoColor=white&labelColor=0d1117" alt="Download Windows build" /></a>
</p>

</div>

<br>

<div align="center">
  <h2>Building from Source</h2>
</div>

### Windows Desktop
Requires the Rust MSVC toolchain and Microsoft Edge WebView2 Runtime (pre-installed on Windows 10/11).

```powershell
cargo build --release -p metrolist-desktop
```

### Android
Requires Rust with `aarch64-linux-android`, `cargo-ndk`, JDK 17, Android SDK 35, and NDK r27c.

```powershell
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release -p metrolist-android
cd android
.\gradlew.bat :app:assembleRelease -PabiFilters=arm64-v8a --no-daemon
```

<br>

<div align="center">
  <h2>Credits</h2>
</div>

- Created and maintained by [Kavesh](https://github.com/KaveshDev)
- [Metrolist](https://github.com/metrolistgroup/metrolist) for the original app, UI architecture, and Material 3 Expressive design
