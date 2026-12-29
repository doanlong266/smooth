<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth</h1>
<p align="center">A shell for Windows 10 and 11 with a floating bar of glass islands and one pill that grows into whatever you need.</p>
<p align="center"><a href="https://github.com/fursonek/smooth/releases/latest">Download</a> · <a href="https://discord.gg/ypYdthMUR6">Discord</a> · <a href="CHANGELOG.md">What is new</a></p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **State: 0.6, early.** It runs, and it is careful with your taskbar, but it is young, so expect
> rough edges. `smooth --try` starts it next to the normal taskbar and changes nothing.

<p align="center"><a href="https://discord.gg/ypYdthMUR6"><img src="docs/images/discord.webp" width="100%" alt="Join us on Discord: get help, show your desktop, talk to the people who build it"></a></p>

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them, within the middle of the bar or to one of its
ends, or put them all on one strip of glass from side to side. Icons grow under the pointer, windows show live previews
that can be dragged to where the window should go, a program that wants you turns amber. It appears on every screen, at
the bottom or at the top. It can hide by itself, always or only while a window reaches it: touch the edge of the screen
and it comes out from under the pointer, spreading to both sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

The home panel opens with the whole month visible. Click the month name to switch between
the month and a single week until you close the panel. To start with a week instead, turn
off *Settings → Home panel → Whole month*. The arrows move one month or one week at a time.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, programs on your desktop, settings, the tools of Windows such as
the Device Manager, files, sums, a few words with a meaning of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it. One slip of the fingers does no harm, nor does Russian typed on the English layout or the other way round.
What you chose for the same letters before comes first.
Choose **Desktop** or **Downloads** below pinned apps to browse inside Start.
Type to filter the current folder, click a subfolder to explore it, or click a file to open it in its default app.
**Esc** clears the filter, then goes back one level. **F5** refreshes the list.
Both shortcuts follow the folder locations set in Windows, including redirected folders.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it, also when it works in WSL), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth with the batteries of your devices, sound output, a volume for every app, brightness
(external monitors too), power mode, colour picker, night light, and the icons other programs keep in the notification area.
The tiles can be chosen and put in order under *Settings → Quick settings*, where more of them wait: dark mode, airplane mode,
hotspot, VPN, battery saver and muting the microphones.

**The language of the keyboard** stands next to them as soon as you have more than one: a click opens the list, the wheel
goes to the next. The clock can have seconds and other dates, the batteries of your Bluetooth devices can be small rings, and what
you do not need can be hidden, all under *Settings → Islands*.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. Smooth follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search; <kbd>→</kbd> at the end of what you typed reaches the buttons of the chosen result |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Apps and windows → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| drag a file onto an app and wait | its window comes forward, or its windows to choose from |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |
| <kbd>Shift</kbd>+*Restart* | restart into the recovery options of Windows |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen. With several monitors, *Settings for* at the top of the pages *Bar*
and *Islands* chooses one of them: whether it has a bar, when that hides, and which islands are left out there.

Turn on *Settings → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

For a separate lock button, go to *Settings → Islands → Lock computer* and choose *Right*.
The padlock sits beside *Show desktop* when both are on the right. One click locks Windows
like <kbd>Win</kbd>+<kbd>L</kbd>. The button is off by default.

If an open window is missing from the bar and Alt+Tab, look under *Settings → Bar → Always show*. Apps that ask to be left out are listed
there, and so are overlays that let clicks through. Switch one on to see its windows.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Islands → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

If a message shows twice, as a banner of Windows and in the pill, choose one of them under *Settings → Notifications*. To keep the pill,
click *Open settings* beside *Windows shows its own banners too* and turn off the banners of that app, but leave its notifications in the
notification center on: Smooth reads them there. To keep the banner, turn off *Show in the pill*.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Download `smooth.exe` from the [latest release](https://github.com/fursonek/smooth/releases/latest), or `smooth-arm64.exe` for a PC with
an ARM processor. It is one file:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

The last one is also a button under *Settings → General* while Smooth is not installed.

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release`; the program is then in `target\release`.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand, and a change counts as soon as the file is saved. They are only deleted if you say so.
*Settings → Privacy* writes the settings into a file for another PC, and reads them from one.

This fork also targets **Windows 10 22H2 (build 19045, x64)**. Use the executable built from this source for Windows 10.
The release link above and the in-app updater point to the upstream Windows 11 builds (x64 or ARM64).
On Windows 10, run `smooth.exe --try` first. Under *Settings → Appearance*, choose *Wallpaper* for a blurred
desktop background or *Solid* for a plain colour. Imported *Live* settings use *Wallpaper* on Windows 10.
While the picture loads or when it is unavailable, the bar uses a solid background.

## Custom widgets

Open *Settings → Islands → Custom widgets → Add from file…* and pick one of the
[example scripts](examples/widgets). Each UTF-8 `.rhai` file returns the text of one widget.
For example, this widget changes when the processor gets busy.

```rhai
if cpu >= 85 {
    "Busy · " + str(cpu) + "%"
} else {
    "CPU " + str(cpu) + "%"
}
```

The bar groups the enabled widgets together. Click the group to manage them or open an active online widget. You can move
the group like other islands. Smooth copies the code into the settings, including when you
export them. Import a file with the same name to replace the saved copy. Removing it from
Smooth leaves the original file alone.

The restricted Rhai runtime provides integer variables `cpu` and `ram` (percent used),
`battery` (percent, or −1 without a battery), `down` and `up` (KiB/s), local `hour`
and `minute`, and the Boolean `charging`. Use `str(n)` for decimal text or `pad(n)` for at
least two digits. Scripts can use arithmetic, local variables and conditions. They have no
file, command or network bindings. Loops, imports and user-defined functions are disabled.
Keep each file within 4096 bytes and 512 operations, returning an integer or a single line
of up to 48 characters. Up to six widgets can be saved. A long label may be shortened on
the bar. Point at the group to read the full labels.

To preview a file with sample data without changing your settings, run
`smooth.exe --render settings-islands preview.png vi widget=examples/widgets/Clock.rhai`.

### Optional online widgets

An [online example](examples/online/CafeF.rhai) is available separately. To use it, import the
file from *Custom widgets* and review the HTTPS hosts in the prompt. Approval is stored locally
for that file name and exact code. On a new PC, reimport the original file to grant access.
Disabling or removing the widget stops polling. The saved list travels with exported settings.

Click the widget to search by name or identifier. Selecting a result saves it and moves it
to the top of the list. Smooth polls the first item only. The panel shows the source time,
marks readings older than 15 minutes and keeps the last reading on connection errors.
Use the gear to manage widgets.

The initial `/*smooth-online … */` block contains TOML. Smooth fetches the declared JSON
documents and images in background workers. The `{query}` placeholder receives the encoded
search term and `{id}` receives the selected identifier in lowercase. Search fields use JSON
pointers relative to each result. Value fields use pointers into an array of source documents
in declaration order. The timestamp accepts Unix seconds, milliseconds and `/Date(ms)/`.
Rhai receives the strings `symbol`, `value`, `change` and `percent` for the bar.

The optional `hours = [9, 16]` setting allows requests from 09:00 up to, but excluding,
16:00 each day in the widget's fixed UTC offset. It applies to quotes, manual refresh,
search, logos and previews. Without `hours`, the widget can run all day. Outside the window,
Smooth keeps the current reading in memory and pauses requests until the next window.
Each refresh starts on an `interval` of 1 to 3600 seconds. Slow requests skip missed
cycles and failures delay retries for at least 30 seconds. The data source sets the
actual frequency of price changes. Reimport updated files under the original name to
replace the saved code and keep the list.

For split weekday sessions, replace `hours` with a `[calendar]` table at the end
of the manifest. Each entry in `periods` contains a start and end in integer HHMM
form, followed by the default label and one label per venue in `markets`.
The end time is exclusive. All network requests pause between periods, at
weekends and on the local dates listed in `holidays`. The clock follows `offset`.
The market ID comes from the JSON pointers `quote_market` or `search_market`.
An unknown market uses the default label. The calendar is local and needs
updated dates for new holidays or special trading days.

The optional example uses the [HOSE schedule](https://staticfile.hsx.vn/Uploads/UploadDocuments/2453338/HTGD_Quy%20dinh%20can%20biet%20khi%20GDCK%20tren%20HOSE_T2.2026.pdf),
[HNX and UPCoM sessions](https://ny.hnx.vn/vi-vn/hoi-dap.html) and [HNX after-hours rules](https://hnx.vn/vi-vn/chi-tiet-tin-60003104-0.html).
The included holiday lists cover [2026](https://staticfile.hsx.vn/Uploads/UploadDocuments/2428610/20251209%20-%20HOSE%20-%20Notice%20of%20trading%20holiday%20schedule%20for%202026%20-%20PV.pdf)
and [2027](https://hnx.vn/vi-vn/chi-tiet-lich-nghi-gd-60024060.html?_page=1).

To colour price values, use an optional `price_fields` array in the same order as
`fields`. A `"price"` entry compares its value to the reference and both limits.
`"ceiling"` and `"floor"` declare the limit fields and also control the colour of
the current price at those limits. Use `"plain"` or omit trailing entries to
keep non-price values neutral. Hover over a warning on the bar to read its cause.

The renderer contacts the specified hosts only with the explicit `online` flag, for example
`smooth.exe --render widget-scripts preview.png vi widget=examples/online/CafeF.rhai online query=ba`.

**Updates** come from inside. When there is a new version, the pill says so; a click shows what is new, and *Update now* brings
it. Smooth is back within a second or two, with the timer still running. If the new version does not start, the old one takes its place
again. Nothing is installed without that click, and *Settings → About* has a switch to stop looking.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 4.2 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Smooth asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/fursonek/smooth/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; Smooth never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light has no public interface. Its tile switches it as long as Windows writes it down the way it does today, and
  otherwise opens the page Windows has for it. Casting has none either, so that tile always opens the page.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, and some games do the same. The Start
  menu of Windows may be seen there for a moment before the one of Smooth takes its place, and Alt+Tab is the one of Windows.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
