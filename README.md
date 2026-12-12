# Wildcrown – Prototyp 5

Ein 3D-First-Person-Dorf-, Erkundungs- und Militärprototyp mit Hauptmenü,
Pause- und Speicherfunktion auf Basis von Bevy 0.20.1.
Szene, Einwohner, Hindernisse, Gebäude, Fragmente und Gegner werden prozedural
erzeugt; externe Assets oder zusätzliche Physik-Plugins sind nicht erforderlich.

## Projektstruktur

- `src/player.rs` – WASD, Springen, Maus-Look, Touch-Steuerung und Interaktion
- `src/inventory.rs` – Holz, Stein, Nahrung, Gold, Waffen und Rüstung (Start:
  30 Holz, 15 Stein, 20 Nahrung und 50 Gold)
- `src/slots.rs` – Bauplätze, Gebäude, zentrales Lager, Job-Tafel und
  Forschungstisch
- `src/villagers.rs` – Einwohner, Einzug, Bewegung und Job-Farbcode
- `src/economy.rs` – 60-Sekunden-Tage, Produktion, Hunger, Löhne und Schmiede
- `src/research.rs` – Baupläne, Fragmente, Animationen und Forschungsmeldungen
- `src/military.rs` – Kampfwerte, Ausrüstung, Truppbefehle und Nahkampf
- `src/enemy_kingdom.rs` – feindliche Wachen, Außenposten, Eroberung und Belohnung
- `src/ui.rs` – Ressourcen-/Tagesanzeige, Bau-, Job-, Forschungs- und Kasernenmenüs
- `src/save_load.rs` – Spielzustände, JSON-Spielstände und Wiederherstellung der Welt
- `.github/workflows/release.yml` – Windows- und Android-Builds bei Tags
- `docs/index.html` – GitHub-Pages-Downloadseite

`src/main.rs` ruft `wildcrown::run()` auf. Das Spiel startet im Hauptmenü.
`src/lib.rs` registriert die Zustände `MainMenu`, `InGame` und `Paused`;
Simulation und Wirtschaft laufen ausschließlich in `InGame`. Für Einwohner
müssen zuerst Hütten gebaut werden; je Hütte ist Platz
für zwei Einwohner. Neue Einwohner ziehen bei mindestens 10 Nahrung alle
15 Sekunden ein und verbrauchen diese 10 Nahrung beim Einzug.

## Lokal starten

Installiere zuerst eine aktuelle stabile Rust-Version sowie unter Windows die
Visual-C++-Buildtools (MSVC und Windows SDK). Im Projektverzeichnis:

```powershell
cargo run
```

Wähle im Hauptmenü „Neues Spiel“. Klicke ins Spielfenster, um die Maus zu
sperren. WASD bewegt, Leertaste springt und Mausbewegung schaut umher. Esc
öffnet das Pause-Menü; dort kann der Spielstand gespeichert oder geladen werden.
Hindernisse benötigen zwei
Interaktionen und geben anschließend fünf Einheiten des passenden Materials.
Leere Bauplätze öffnen mit E das Baumenü: 1 Hütte, 2 Bauernhof, 3
Holzfällerlager und 4 Proviant- & Schatzlager. Nach der Forschung erscheinen
zusätzlich Schmiede, Kaserne und Steinbruch in der Bauliste. Die Anschlagtafel
ist vor dem Startpunkt; E öffnet die Jobliste, in der Einwohner-Jobs per Button
geändert werden. Esc schließt Menüs.

Ein Ingame-Tag dauert 60 Sekunden (je 30 Sekunden Tag und Nacht). Tagsüber
produzieren beschäftigte, nicht hungrige Einwohner alle 10 Sekunden: Bauern
3 Nahrung, Holzfäller 2 Holz. Zum Tageswechsel verbraucht jeder Einwohner
2 Nahrung; Beschäftigte kosten 5 Gold pro Tag. Hunger oder Streik werden in der
Job-Tafel angezeigt.

## Erkundung und Forschung

Der Forschungstisch steht im Dorf. Interagiere mit E, um die Fragmentstände
anzusehen. Auf dem Testgelände liegen je drei Fragmente für Schmiede und
Kaserne außerhalb des Dorfes; sammle sie mit E ein. Das passende
Forschungsschaltfeld wird bei 3/3 Fragmenten und mindestens 20 Gold aktiv.
Nach dem Zusammensetzen wird das Gebäude in der Bauliste verfügbar. Ein
Schmied-Einwohner produziert alle 20 Arbeitssekunden je eine Waffe und
Rüstung, sofern 2 Holz und 3 Stein vorhanden sind. Ein gebauter Steinbruch
fördert tagsüber alle 20 Sekunden 2 Stein.

Der Steinbruch-Bauplan ist im Forschungssystem angelegt, hat in diesem
Testgelände aber noch keine eigenen Sammelfragmente.

## Militär und Eroberung

Nach der Erforschung und dem Bau der Kaserne öffnet E das Kasernenmenü. Dort
können arbeitslose Einwohner als Soldaten angeworben, bis Stufe 3 trainiert und
mit in der Schmiede hergestellten Waffen und Rüstungen ausgestattet werden.
Training kostet 30 Gold für Stufe 2 und 60 Gold für Stufe 3. Ein Soldat kostet
15 Gold Grundlohn pro Tag, zusätzlich 5 Gold je Trainingsstufe über Stufe 1
sowie 5/10 Gold je nach Ausrüstungsstufe.

Nimm bis zu fünf Soldaten in den Trupp auf. Während der Erkundung bedeuten
`1` Folgen, `2` Angreifen und `3` Position halten. Mit Linksklick greift der
Spieler Gegner im Nahbereich an, wenn die Maus gesperrt und kein Menü geöffnet
ist. Der Test-Außenposten mit drei Wachen liegt am südlichen Kartenrand.
Besiege alle Wachen, um sofort 100 Gold, 20 Holz und 20 Stein zu erhalten;
danach zahlt jeder eroberte Außenposten täglich 25 Gold Tribut.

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
Baumenü-Auswahl erfolgt durch Tippen auf die horizontale Auswahlposition des
Gebäudes. Die Pause-Schaltfläche befindet sich oben rechts.

## Speichern und Laden

„Spiel speichern“ schreibt den vollständigen Spielstand als JSON in den
App-Datenordner unter `Wildcrown/savegame.json` (unter Windows typischerweise
`%LOCALAPPDATA%\Wildcrown\savegame.json`; auf Android in den verfügbaren
App-Datenpfad). Das Hauptmenü zeigt „Spiel laden“ erst an, wenn eine Datei
vorhanden ist. Speicher- und Ladefehler erscheinen im Menü und im Log.

Schnelltest: „Neues Spiel“ starten, Ressourcen sammeln oder ein Gebäude bauen,
über Esc pausieren und speichern. Danach „Zurück zum Hauptmenü“ wählen, „Spiel
laden“ starten und prüfen, dass Position, Ressourcen, Gebäude und Tageszeit
wiederhergestellt wurden.

Für JSON-Spielstände verwendet `Cargo.toml` die Crates `serde` (mit
`derive`), `serde_json` und `dirs` für den plattformabhängigen Speicherpfad.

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
über die GitHub-API. Sie ist zusätzlich als installierbare PWA eingerichtet:
Auf Android kann sie über das Installieren-Menü des Browsers oder „Zum
Startbildschirm“ hinzugefügt werden. Das installiert nur die Download-Webseite,
nicht das native 3D-Spiel; dafür bleibt die APK erforderlich.

## Sicherheit und Signaturen

Release-Dateien können von Windows SmartScreen oder Android Play Protect als
unbekannt eingestuft werden. Die Website kann solche Warnungen nicht abschalten.
Die APK wird im Workflow signiert; für fortlaufende Updates muss ein dauerhaftes
Keystore-Paar als `ANDROID_RELEASE_KEYSTORE_BASE64` und
`ANDROID_RELEASE_KEYSTORE_PASSWORD` in den Repository-Secrets hinterlegt sein.
Ohne dieses Paar verwendet der Workflow einen temporären Schlüssel.

Die Windows-EXE wird nur dann mit Authenticode signiert, wenn ein gültiges,
vertrauenswürdiges Code-Signing-Zertifikat als `WINDOWS_SIGNING_CERT_BASE64`
(PFX-Datei Base64-kodiert) und `WINDOWS_SIGNING_CERT_PASSWORD` hinterlegt ist.
Ein selbstsigniertes Zertifikat beseitigt SmartScreen-Warnungen nicht. Neue
Releases enthalten außerdem SHA-256-Prüfsummen; diese belegen die Integrität
der heruntergeladenen Datei, aber nicht die Identität des Herausgebers.
