# Wildcrown – Prototyp 2

Ein 3D-First-Person-Dorfprototyp mit Bevy 0.20.1. Die Szene, Einwohner,
Hindernisse und Gebäude werden prozedural erzeugt; externe Assets oder
zusätzliche Physik-Plugins sind nicht erforderlich.

## Projektstruktur

- `src/player.rs` – WASD, Springen, Maus-Look, Touch-Steuerung und Interaktion
- `src/inventory.rs` – Holz, Stein, Nahrung und Gold (Start: 30 Holz, 15 Stein,
  20 Nahrung und 50 Gold)
- `src/slots.rs` – Bauplätze, Gebäude, zentrale Lager und Job-Tafel
- `src/villagers.rs` – Einwohner, Einzug, Bewegung und Job-Farbcode
- `src/economy.rs` – 60-Sekunden-Tage, Produktion, Hunger und Löhne
- `src/ui.rs` – Ressourcen-/Tagesanzeige, Bau- und Job-Tafel-Menüs
- `.github/workflows/release.yml` – Windows- und Android-Builds bei Tags
- `docs/index.html` – GitHub-Pages-Downloadseite

`src/main.rs` ruft `wildcrown::run()` auf. Diese Funktion in `src/lib.rs`
registriert Ressourcen, Startsysteme und Update-Systeme in einer geordneten
Kette. Für Einwohner müssen zuerst Hütten gebaut werden; je Hütte ist Platz
für zwei Einwohner. Neue Einwohner ziehen bei mindestens 10 Nahrung alle
15 Sekunden ein und verbrauchen diese 10 Nahrung beim Einzug.

## Lokal starten

Installiere zuerst eine aktuelle stabile Rust-Version sowie unter Windows die
Visual-C++-Buildtools (MSVC und Windows SDK). Im Projektverzeichnis:

```powershell
cargo run
```

Klicke ins Spielfenster, um die Maus zu sperren. WASD bewegt, Leertaste springt,
Mausbewegung schaut umher und Esc entsperrt die Maus. Hindernisse benötigen zwei
Interaktionen und geben anschließend fünf Einheiten des passenden Materials.
Leere Bauplätze öffnen mit E das Baumenü: 1 Hütte, 2 Bauernhof, 3
Holzfällerlager und 4 Proviant- & Schatzlager. Die Anschlagtafel ist vor dem
Startpunkt; E öffnet die Jobliste, in der Einwohner-Jobs per Button zyklisch
geändert werden. Esc schließt sie.

Ein Ingame-Tag dauert 60 Sekunden (je 30 Sekunden Tag und Nacht). Tagsüber
produzieren beschäftigte, nicht hungrige Einwohner alle 10 Sekunden: Bauern
3 Nahrung, Holzfäller 2 Holz. Zum Tageswechsel verbraucht jeder Einwohner
2 Nahrung; Beschäftigte kosten 5 Gold pro Tag. Hunger oder Streik werden in der
Job-Tafel angezeigt.

Für den Android-Build wird `cargo-apk` verwendet. Bevy kennzeichnet diesen
NativeActivity-Packaging-Weg inzwischen als veraltet; für den Prototyp ist er
jedoch der einfachste Weg zu einer installierbaren APK. Android SDK und NDK
müssen installiert und `ANDROID_HOME`/`ANDROID_NDK_HOME` gesetzt sein:

```powershell
rustup target add aarch64-linux-android
cargo install cargo-apk
cargo apk build --lib --release --target aarch64-linux-android
```

Auf Android bewegt ein Finger auf der linken Bildschirmhälfte, ein Fingerzug
rechts schaut umher. Unten rechts liegen die Aktions- und Sprungzonen; die
Baumenü-Auswahl erfolgt durch Tippen in eines der vier Bildschirmviertel.

## GitHub und Releases

Setze `origin` auf dein GitHub-Repository (bei einem neuen lokalen Repository
stattdessen `git remote add origin <URL>`) und pushe den ersten Stand:

```powershell
git remote set-url origin https://github.com/Kalyptryx/Wildcrown.git
git add .
git commit -m "Create Wildcrown prototype"
git branch -M main
git push -u origin main
```

Der Tag muss zur `version` in `Cargo.toml` passen. Erhöhe die Paketversion vor
jeder weiteren Veröffentlichung. Ein Tag `v0.1.0` startet beide Builds und erstellt ein GitHub Release mit
`wildcrown-windows.exe` und `wildcrown-android.apk`:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

Damit spätere APK-Versionen als Update über eine bestehende Installation
installiert werden können, hinterlege in den GitHub-Repository-Secrets
`ANDROID_RELEASE_KEYSTORE_BASE64` und `ANDROID_RELEASE_KEYSTORE_PASSWORD`.
Ohne diese Secrets erzeugt der Workflow einen temporären Signaturschlüssel;
die APK ist installierbar, für spätere Releases muss die alte Version jedoch
zuerst deinstalliert werden.

Aktiviere GitHub Pages in den Repository-Einstellungen mit dem Branch `main`
und dem Ordner `/docs`. Die Downloadseite liest die Assets des neuesten Releases
über die GitHub-API.
