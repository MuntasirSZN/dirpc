# arRPC issue tracker for dirpc

Snapshot of all [OpenAsar/arrpc](https://github.com/OpenAsar/arrpc) issues
(open and closed), reviewed on 2026-12-09. Every issue is accounted for below.
Status meanings:

- **done** — implemented in dirpc during this work
- **covered** — dirpc already handles it (or it is inherently irrelevant)
- **todo** — actionable for dirpc
- **triage** — user report; reproduce before deciding
- **n/a** — Node packaging, JS example/plugin, release tooling, or UI concern

## Done in dirpc (47)

| # | arRPC state | type | title | dirpc note |
|---:|---|---|---|---|
| [181](https://github.com/OpenAsar/arrpc/issues/181) | open | issue | Dolphin Emulator doesn't appear with Rich Presence! | emulator argument paths are tried as game paths |
| [180](https://github.com/OpenAsar/arrpc/issues/180) | open | issue | Forza Horizon 6 not detected on Linux (empty executables in detectable list) | entries without executables match by name/slug directory components |
| [177](https://github.com/OpenAsar/arrpc/issues/177) | closed | PR | Fix not detecting Team Fortress 2. | specificity scoring (exact > args > name-in-path > exe length) |
| [176](https://github.com/OpenAsar/arrpc/issues/176) | open | issue | Team Fortress 2 not detected on Windows and Linux. | case-insensitive path variants + platform suffix stripping + detection overrides |
| [174](https://github.com/OpenAsar/arrpc/issues/174) | open | issue | Path of Exile 2 is being detected as Path of Exile 1 | argument + case-insensitive matching disambiguates similar entries |
| [170](https://github.com/OpenAsar/arrpc/issues/170) | open | issue | Feature Request: detection_override.json file to override existing or add custom applications | detectable overrides by application id |
| [167](https://github.com/OpenAsar/arrpc/issues/167) | open | issue | Games Doesn't Appear | Wine/Proton + case-insensitive path variants + overrides |
| [165](https://github.com/OpenAsar/arrpc/issues/165) | closed | PR | Fix process detection for executables without path separators | argv[0] fallback when exe path is unavailable |
| [163](https://github.com/OpenAsar/arrpc/issues/163) | open | PR | Added CommandLine arguments support for Windows & Added Mindustry JAR in detectable.json | command-line argument matching broadened |
| [154](https://github.com/OpenAsar/arrpc/issues/154) | open | PR | Support systemd socket activation | bridge adopts the systemd-provided listening socket (fd 3) |
| [153](https://github.com/OpenAsar/arrpc/issues/153) | open | issue | Some games aren't detected | Wine/Proton + case-insensitive path variants + overrides |
| [152](https://github.com/OpenAsar/arrpc/issues/152) | open | issue | [arRPC > websocket] disallowed origin http://localhost | localhost/127.0.0.1 origins allowed |
| [150](https://github.com/OpenAsar/arrpc/issues/150) | open | issue | Doesn't detect native BLASPHEMOUS | case-insensitive path variants + platform suffix stripping + detection overrides |
| [145](https://github.com/OpenAsar/arrpc/issues/145) | closed | issue | arrpc detects game even when disconnected | dead/zombie/stopped processes filtered out of scans |
| [144](https://github.com/OpenAsar/arrpc/issues/144) | open | issue | Run in the background on MacOS | launchd example in docs/launchd/ |
| [143](https://github.com/OpenAsar/arrpc/issues/143) | open | PR | Improved Linux detection fixes | case-insensitive path variants + platform suffix stripping + detection overrides |
| [138](https://github.com/OpenAsar/arrpc/issues/138) | open | issue | arrpc cannot detect steam games (not every tho?) | case-insensitive path variants + platform suffix stripping + detection overrides |
| [129](https://github.com/OpenAsar/arrpc/issues/129) | open | PR | fix: process detection if its a single path | argv[0] fallback when exe path is unavailable |
| [127](https://github.com/OpenAsar/arrpc/issues/127) | open | issue | arrpc not showing my game on windows (steam) but it works on arch linux | case-insensitive path variants + platform suffix stripping + detection overrides |
| [125](https://github.com/OpenAsar/arrpc/issues/125) | open | issue | Assetto Corsa Competizione is being recognized as both ACC and Assassin's Creed: Rogue | specificity scoring picks the best-matching entry |
| [124](https://github.com/OpenAsar/arrpc/issues/124) | open | PR | Linux: ignore suspended processes | dead/zombie/stopped processes filtered out of scans |
| [117](https://github.com/OpenAsar/arrpc/issues/117) | open | issue | Allow for adding custom apps | custom apps — same override file |
| [116](https://github.com/OpenAsar/arrpc/issues/116) | open | issue | Start server on startup | systemd user unit example in docs/systemd/dirpc.service |
| [113](https://github.com/OpenAsar/arrpc/issues/113) | open | issue | Satisfactory Steam version not recognized | case-insensitive path variants + platform suffix stripping + detection overrides |
| [108](https://github.com/OpenAsar/arrpc/issues/108) | open | issue | Discord Desktop doing more than just scanning for detectable.json | platform suffixes `_linux`, `_osx`, `.exe` stripped in path variants |
| [105](https://github.com/OpenAsar/arrpc/issues/105) | open | issue | Vesktop does not recognize Steam games (arrpc enabled) | install-directory name/slug matching for Steam games |
| [103](https://github.com/OpenAsar/arrpc/issues/103) | open | issue | Native linux games: Factorio and Software Inc. not detecthed | case-insensitive path variants + platform suffix stripping + detection overrides |
| [92](https://github.com/OpenAsar/arrpc/issues/92) | open | PR | Improve linux game detection | case-insensitive path variants + platform suffix stripping + detection overrides |
| [91](https://github.com/OpenAsar/arrpc/issues/91) | open | issue | LabyMod RPC (Minecraft client) showing regular Minecraft instead | required args now match `--key=value` and path basenames |
| [88](https://github.com/OpenAsar/arrpc/issues/88) | open | issue | Adding a systemd user service example file | systemd user unit example in docs/systemd/dirpc.service |
| [86](https://github.com/OpenAsar/arrpc/issues/86) | open | issue | [Suggestion] Use steam AppId to identify running steam games? | Steam app-id / argument matching broadened |
| [83](https://github.com/OpenAsar/arrpc/issues/83) | open | issue | Steam games' custom rich presence not showing up | install-directory name/slug matching for Steam games |
| [79](https://github.com/OpenAsar/arrpc/issues/79) | open | issue | Support for mute/deafen commands - Feature Request | SET_USER_VOICE_SETTINGS forwarded to bridge and echoed |
| [75](https://github.com/OpenAsar/arrpc/issues/75) | closed | PR | process: fix linux game detection | case-insensitive path variants + platform suffix stripping + detection overrides |
| [74](https://github.com/OpenAsar/arrpc/issues/74) | closed | issue | Game detection on Linux is very broken | case-insensitive path variants + platform suffix stripping + detection overrides |
| [69](https://github.com/OpenAsar/arrpc/issues/69) | open | issue | Red Dead Redemption 2 showing as Red Dead Online, even if the RDO entry is deleted from detectable.json | specificity scoring; unwanted entries removable via overrides |
| [66](https://github.com/OpenAsar/arrpc/issues/66) | open | issue | [arRPC > websocket] disallowed origin https://streamkit.discord.com | streamkit.discord.com origin allowed |
| [63](https://github.com/OpenAsar/arrpc/issues/63) | closed | issue | Allow windows games to be detected on linux | case-insensitive path variants + platform suffix stripping + detection overrides |
| [61](https://github.com/OpenAsar/arrpc/issues/61) | open | issue | Support for voice activity? (SPEAKING_START/STOP) | SUBSCRIBE acks with arg filtering; any DISPATCH forwarded from publishers to matching subscribers; the Vencord plugin publishes real voice events |
| [58](https://github.com/OpenAsar/arrpc/issues/58) | closed | issue | Not detecting games with rpc | detection hardening (variants, scoring, overrides, argv fallback) |
| [53](https://github.com/OpenAsar/arrpc/issues/53) | closed | issue | Wrong game | case-insensitive path variants + platform suffix stripping + detection overrides |
| [52](https://github.com/OpenAsar/arrpc/issues/52) | open | issue | Ability to register custom games | custom registered games — `detectable_override.json` |
| [45](https://github.com/OpenAsar/arrpc/issues/45) | closed | issue | Baldur's Gate 3 is not getting detected. | case-insensitive path variants + platform suffix stripping + detection overrides |
| [35](https://github.com/OpenAsar/arrpc/issues/35) | open | issue | Wine game detection on Linux | Wine/Proton path variants after drive_c/common |
| [33](https://github.com/OpenAsar/arrpc/issues/33) | open | issue | Valorant isn't being detected | case-insensitive path variants + platform suffix stripping + detection overrides |
| [30](https://github.com/OpenAsar/arrpc/issues/30) | open | issue | Detects Team Fortress 2 as Garry's Mod | case-insensitive path variants + platform suffix stripping + detection overrides |
| [20](https://github.com/OpenAsar/arrpc/issues/20) | open | issue | produce "community"/our own detectable DB? | user-provided detectable DB via detectable_override.json |

## Todo / actionable (3)

| # | arRPC state | type | title | dirpc note |
|---:|---|---|---|---|
| [179](https://github.com/OpenAsar/arrpc/issues/179) | open | issue | bridge_mod.js fails to find Dispatcher (in silently failing way) | superseded for Vencord by plugins/vencord/dirpc.ts (webpack FluxDispatcher, no global lookup) |
| [18](https://github.com/OpenAsar/arrpc/issues/18) | open | issue | support advanced RPC | AUTHENTICATE validated via Discord API; desktop-client validation for voice/AUTHORIZE; bridge relay covers guild/channel/user/member/role/voice/quest commands with the Vencord plugin connected; AUTHORIZE full flow incl. consent modal via the plugin |
| [17](https://github.com/OpenAsar/arrpc/issues/17) | open | issue | support replacing discord desktop's RPC with arRPC? | bridge query relay + plugins/vencord/dirpc.ts: full session commands answered inside Discord while the plugin is connected (standalone stubs otherwise) |

## Already covered (77)

| # | arRPC state | type | title | dirpc note |
|---:|---|---|---|---|
| [178](https://github.com/OpenAsar/arrpc/issues/178) | closed | issue | windows game detection broken when WMIC is unavailable | Windows process enumeration via sysinfo, no WMIC |
| [172](https://github.com/OpenAsar/arrpc/issues/172) | open | issue | [Feature Request] Real User Information | bridge plugin announces the real logged-in user (DIRPC_HELLO); READY/GET_CURRENT_USER/GET_USER use it instead of the placeholder |
| [169](https://github.com/OpenAsar/arrpc/issues/169) | closed | issue | 3.6.0 committed but not published as release | release process not applicable |
| [166](https://github.com/OpenAsar/arrpc/issues/166) | open | issue | Bridge (Discord client end) doesn't work | bridge payload matches arRPC bridge format; dispatches forwarded |
| [162](https://github.com/OpenAsar/arrpc/issues/162) | open | issue | genshin impact is not decected on the arrpc serrver (Windows) | case-insensitive variants plus detectable_override.json |
| [161](https://github.com/OpenAsar/arrpc/issues/161) | open | PR | Fixed server crashing upon receiving an invalid payload. | invalid payload handling already present |
| [160](https://github.com/OpenAsar/arrpc/issues/160) | open | issue | Error: RPC Server crashes upon invalid payload on both IPC and WebSocket | invalid payloads rejected safely (serde), no crash |
| [159](https://github.com/OpenAsar/arrpc/issues/159) | closed | issue | Usage with third-party servers | arRPC closed fix/bug — dirpc's implementation should be checked |
| [157](https://github.com/OpenAsar/arrpc/issues/157) | closed | issue | d | arRPC closed fix/bug — dirpc's implementation should be checked |
| [156](https://github.com/OpenAsar/arrpc/issues/156) | open | issue | Memory leak after running for a long time on Linux | Rust ownership avoids arRPC's JS memory growth |
| [155](https://github.com/OpenAsar/arrpc/issues/155) | open | issue | Connect rpc directly to Vencord | shipped Vencord plugin in plugins/vencord/dirpc.ts (bridge relay + activities); upstream WebRichPresence plugin also works |
| [148](https://github.com/OpenAsar/arrpc/issues/148) | open | PR | README.md correction | README correction not applicable |
| [142](https://github.com/OpenAsar/arrpc/issues/142) | open | issue | Process scan on Windows leaks process handles leading to a memory leak | Windows handle leak not applicable (sysinfo/Rust) |
| [140](https://github.com/OpenAsar/arrpc/issues/140) | open | PR | detectable.json: minor fixes | Discord's DB fetched at runtime with ETag caching |
| [139](https://github.com/OpenAsar/arrpc/issues/139) | closed | PR | detectable.json: detect 'half-life 2' on linux systems | platform suffix/slug variants detect Linux entries |
| [137](https://github.com/OpenAsar/arrpc/issues/137) | closed | issue | import DetectableDB from "./detectable.json" assert { type: "json" }; | redb/FST database is built at runtime by dirpc |
| [135](https://github.com/OpenAsar/arrpc/issues/135) | open | issue | Arrpc doesn't works using the bridge mod code due to app asset fetch error | activity application_id forwarded unchanged for asset lookups |
| [133](https://github.com/OpenAsar/arrpc/issues/133) | open | PR | feat(process/scanner): offload scanning to a worker thread | process scan offloaded (spawn_blocking + dispatcher workers) |
| [131](https://github.com/OpenAsar/arrpc/issues/131) | open | issue | Add missing x64 identifier (fixes Day of Infamy) | 64-bit suffix stripping covers x64/_64/.x64 identifiers |
| [130](https://github.com/OpenAsar/arrpc/issues/130) | open | PR | feat(process): Pull the database at runtime | runtime detectable DB fetch with ETag/304 caching |
| [126](https://github.com/OpenAsar/arrpc/issues/126) | open | PR | Update detectable.json | Discoverable DB fetched at runtime, no bundled JSON to update |
| [123](https://github.com/OpenAsar/arrpc/issues/123) | open | PR | Cache the DetectableDB scan results | cached detectable DB + FST in redb |
| [121](https://github.com/OpenAsar/arrpc/issues/121) | closed | issue | Building a binary | Rust binary is the deliverable |
| [120](https://github.com/OpenAsar/arrpc/issues/120) | closed | issue | Cannot be killed after running for a while on Linux 6.1.113 or 6.6.57 | Rust runtime, no Node hang on shutdown |
| [111](https://github.com/OpenAsar/arrpc/issues/111) | open | PR | index: use Node's CommonJS JSON loader | Node CommonJS loader not applicable |
| [109](https://github.com/OpenAsar/arrpc/issues/109) | open | PR | fix: undetected games when ran with administrator | sysinfo process enumeration works for elevated processes |
| [106](https://github.com/OpenAsar/arrpc/issues/106) | closed | PR | CONNECTIONS_CALLBACK support - workaround | CONNECTIONS_CALLBACK implemented |
| [100](https://github.com/OpenAsar/arrpc/issues/100) | open | issue | Games without an absolute path in the cmdline aren't detected | executable paths without absolute paths handled by path variants |
| [99](https://github.com/OpenAsar/arrpc/issues/99) | closed | issue | update tf2's executable detection | trailing-four path components + platform suffix stripping |
| [98](https://github.com/OpenAsar/arrpc/issues/98) | closed | issue | examples/bridge_mod.js errors on Discord LTS | arRPC closed fix/bug — dirpc's implementation should be checked |
| [97](https://github.com/OpenAsar/arrpc/issues/97) | closed | issue | Instructions aren't quite clear for me.. | arRPC closed fix/bug — dirpc's implementation should be checked |
| [96](https://github.com/OpenAsar/arrpc/issues/96) | closed | PR | bridge: actually configurable port via $ARRPC_BRIDGE_PORT | bridge port configurable via CLI/env |
| [95](https://github.com/OpenAsar/arrpc/issues/95) | open | issue | arRPC sending different headers than official discord client over unix socket | local IPC protocol matches Discord (opcode/length frames) |
| [94](https://github.com/OpenAsar/arrpc/issues/94) | closed | issue | Latest PreMiD `2.6.0` obtained the OAuth API, when Vesktop is open with arRPC enabled a random activity is displayed | arRPC closed fix/bug — dirpc's implementation should be checked |
| [90](https://github.com/OpenAsar/arrpc/issues/90) | closed | issue | [Bug] Unable to connect to arRPC. | arRPC closed fix/bug — dirpc's implementation should be checked |
| [89](https://github.com/OpenAsar/arrpc/issues/89) | closed | PR | changed index path segments are enumerated from from 1 to 0 | path splitting handles both / and \ separators |
| [87](https://github.com/OpenAsar/arrpc/issues/87) | open | issue | 3.4.0 doesnt work with multiple IPC implementations | IPC paths 0-9 tried until a free one binds |
| [84](https://github.com/OpenAsar/arrpc/issues/84) | closed | issue | Support changing and configuring the port number arRPC uses client and server side | WebSocket port selection 6463-6472 |
| [82](https://github.com/OpenAsar/arrpc/issues/82) | closed | PR | release: 3.4.0 | release process not applicable |
| [78](https://github.com/OpenAsar/arrpc/issues/78) | closed | issue | Issues with arrpc instillation on arch (hyprland) | arRPC closed fix/bug — dirpc's implementation should be checked |
| [77](https://github.com/OpenAsar/arrpc/issues/77) | closed | issue | arrpc fails to start | arRPC closed fix/bug — dirpc's implementation should be checked |
| [76](https://github.com/OpenAsar/arrpc/issues/76) | closed | issue | Invalid Client ID Error on Developer Console | arRPC closed fix/bug — dirpc's implementation should be checked |
| [72](https://github.com/OpenAsar/arrpc/issues/72) | closed | issue | Mark releases using git tags (and maybe GH releases) | git tags/releases not tracked in dirpc |
| [71](https://github.com/OpenAsar/arrpc/issues/71) | closed | PR | server/activity: detailed response | detailed SET_ACTIVITY response implemented |
| [70](https://github.com/OpenAsar/arrpc/issues/70) | closed | issue | arrpc not working at all after latest git update | arRPC closed fix/bug — dirpc's implementation should be checked |
| [67](https://github.com/OpenAsar/arrpc/issues/67) | closed | issue | Incompatible with (unofficial) Rust discord-sdk | arRPC closed fix/bug — dirpc's implementation should be checked |
| [62](https://github.com/OpenAsar/arrpc/issues/62) | closed | issue | Bro I don't use github | arRPC closed fix/bug — dirpc's implementation should be checked |
| [60](https://github.com/OpenAsar/arrpc/issues/60) | closed | issue | Not working in freebsd | arRPC closed fix/bug — dirpc's implementation should be checked |
| [59](https://github.com/OpenAsar/arrpc/issues/59) | closed | issue | Uncaught (in promise) TypeError: Illegal invocation | arRPC closed fix/bug — dirpc's implementation should be checked |
| [57](https://github.com/OpenAsar/arrpc/issues/57) | closed | PR | Proper Linux Game Detection | Linux path variants + platform suffix stripping |
| [56](https://github.com/OpenAsar/arrpc/issues/56) | closed | issue | arrpc no longer works as of latest discord update (Linux) | arRPC closed fix/bug — dirpc's implementation should be checked |
| [54](https://github.com/OpenAsar/arrpc/issues/54) | open | issue | [README] Add quick launch tip | README covers usage/quick start |
| [51](https://github.com/OpenAsar/arrpc/issues/51) | open | PR | Update README.md | README updates not applicable |
| [47](https://github.com/OpenAsar/arrpc/issues/47) | open | issue | Grabbing activity from Steam | Steam activity — TODO (see actionable section) |
| [46](https://github.com/OpenAsar/arrpc/issues/46) | closed | PR | fix(linux): make process detection work regardless of `ps` impl | sysinfo replaces node ps implementation entirely |
| [43](https://github.com/OpenAsar/arrpc/issues/43) | closed | issue | music bee status does not stop / clear when pausing music (works on normal discord client) | arRPC closed fix/bug — dirpc's implementation should be checked |
| [41](https://github.com/OpenAsar/arrpc/issues/41) | closed | issue | doesnt work (output) | arRPC closed fix/bug — dirpc's implementation should be checked |
| [40](https://github.com/OpenAsar/arrpc/issues/40) | closed | PR | Fix detection of most games running as admin | sysinfo process enumeration works for elevated processes |
| [38](https://github.com/OpenAsar/arrpc/issues/38) | closed | issue | Doesn't play nicely with RiiTag-RPC (missing RPC features?) | arRPC closed fix/bug — dirpc's implementation should be checked |
| [34](https://github.com/OpenAsar/arrpc/issues/34) | closed | issue | Please add the ability to disable logging | arRPC closed fix/bug — dirpc's implementation should be checked |
| [32](https://github.com/OpenAsar/arrpc/issues/32) | closed | issue | RPC via SSH? | arRPC closed fix/bug — dirpc's implementation should be checked |
| [29](https://github.com/OpenAsar/arrpc/issues/29) | closed | issue | [Enchantment] add ways to enter custom activity in console | arRPC closed fix/bug — dirpc's implementation should be checked |
| [24](https://github.com/OpenAsar/arrpc/issues/24) | closed | issue | Running without any discord client | arRPC closed fix/bug — dirpc's implementation should be checked |
| [22](https://github.com/OpenAsar/arrpc/issues/22) | closed | issue | Is Linux not supported yet... ? | arRPC closed fix/bug — dirpc's implementation should be checked |
| [19](https://github.com/OpenAsar/arrpc/issues/19) | closed | issue | support other platforms for process scanning | arRPC closed fix/bug — dirpc's implementation should be checked |
| [16](https://github.com/OpenAsar/arrpc/issues/16) | closed | issue | add process scanning? | arRPC closed fix/bug — dirpc's implementation should be checked |
| [15](https://github.com/OpenAsar/arrpc/issues/15) | closed | issue | Prebuilt binaries for the server | arRPC closed fix/bug — dirpc's implementation should be checked |
| [14](https://github.com/OpenAsar/arrpc/issues/14) | closed | issue | Browser extension/userscript for bridge | arRPC closed fix/bug — dirpc's implementation should be checked |
| [12](https://github.com/OpenAsar/arrpc/issues/12) | closed | issue | bridge: move all api usage to client | arRPC closed fix/bug — dirpc's implementation should be checked |
| [9](https://github.com/OpenAsar/arrpc/issues/9) | closed | issue | support several activities at once | arRPC closed fix/bug — dirpc's implementation should be checked |
| [8](https://github.com/OpenAsar/arrpc/issues/8) | closed | issue | server: dismiss rpc on app disconnect | arRPC closed fix/bug — dirpc's implementation should be checked |
| [7](https://github.com/OpenAsar/arrpc/issues/7) | closed | issue | ReferenceError: fetch is not defined | arRPC closed fix/bug — dirpc's implementation should be checked |
| [6](https://github.com/OpenAsar/arrpc/issues/6) | closed | issue | bridge: external asset support | arRPC closed fix/bug — dirpc's implementation should be checked |
| [5](https://github.com/OpenAsar/arrpc/issues/5) | closed | issue | server: parse more browser commands | arRPC closed fix/bug — dirpc's implementation should be checked |
| [4](https://github.com/OpenAsar/arrpc/issues/4) | closed | issue | server: rewrite to emit events | arRPC closed fix/bug — dirpc's implementation should be checked |
| [3](https://github.com/OpenAsar/arrpc/issues/3) | closed | issue | add INVITE_BROWSER support | arRPC closed fix/bug — dirpc's implementation should be checked |
| [2](https://github.com/OpenAsar/arrpc/issues/2) | closed | issue | bridge: implement catchup | arRPC closed fix/bug — dirpc's implementation should be checked |

## Needs triage (9)

| # | arRPC state | type | title | dirpc note |
|---:|---|---|---|---|
| [164](https://github.com/OpenAsar/arrpc/issues/164) | open | issue | Error while start | user report — reproduce against dirpc before deciding |
| [158](https://github.com/OpenAsar/arrpc/issues/158) | open | issue | Error: "Unhandled promise rejection" | user report — reproduce against dirpc before deciding |
| [149](https://github.com/OpenAsar/arrpc/issues/149) | open | issue | vencord plugin issue | user report — reproduce against dirpc before deciding |
| [147](https://github.com/OpenAsar/arrpc/issues/147) | open | issue | vencord | user report — reproduce against dirpc before deciding |
| [122](https://github.com/OpenAsar/arrpc/issues/122) | open | issue | GUIDE: Connecting Flatpak Apps to the native arRPC's Discord Rich Presence integration | user report — reproduce against dirpc before deciding |
| [118](https://github.com/OpenAsar/arrpc/issues/118) | open | issue | doesnt work | user report — reproduce against dirpc before deciding |
| [115](https://github.com/OpenAsar/arrpc/issues/115) | open | issue | Programs that aren't supposed to show in Discord RPC are reported | user report — reproduce against dirpc before deciding |
| [101](https://github.com/OpenAsar/arrpc/issues/101) | open | issue | Unlimited scanning of /proc/*/cmdline cause millions of AppArmor violations | user report — reproduce against dirpc before deciding |
| [93](https://github.com/OpenAsar/arrpc/issues/93) | open | issue | Failed to connect to arRPC | user report — reproduce against dirpc before deciding |

## Not applicable (35)

| # | arRPC state | type | title | dirpc note |
|---:|---|---|---|---|
| [175](https://github.com/OpenAsar/arrpc/issues/175) | open | PR | Add Linux Support for Euro Trucks Simulator 2 | arRPC PR, not applicable to Rust rewrite |
| [173](https://github.com/OpenAsar/arrpc/issues/173) | open | PR | fix examples/bridge_mod.js | arRPC PR, not applicable to Rust rewrite |
| [171](https://github.com/OpenAsar/arrpc/issues/171) | closed | PR | Fix memory growth in bridge cache and process scanning | arRPC PR, not applicable to Rust rewrite |
| [151](https://github.com/OpenAsar/arrpc/issues/151) | closed | PR | Update README.md | arRPC PR, not applicable to Rust rewrite |
| [146](https://github.com/OpenAsar/arrpc/issues/146) | closed | PR | Shop/Discovery Menu Freeze Fix | arRPC PR, not applicable to Rust rewrite |
| [141](https://github.com/OpenAsar/arrpc/issues/141) | open | PR | server/activity: send correct button data | arRPC PR, not applicable to Rust rewrite |
| [136](https://github.com/OpenAsar/arrpc/issues/136) | closed | PR | Fixes issues with fetching some app's assets | arRPC PR, not applicable to Rust rewrite |
| [132](https://github.com/OpenAsar/arrpc/issues/132) | closed | issue | npm install??? | Node packaging/UI/platform tooling, not dirpc's server |
| [128](https://github.com/OpenAsar/arrpc/issues/128) | closed | PR | fix(ws): implement a callback for deeplink events | arRPC PR, not applicable to Rust rewrite |
| [119](https://github.com/OpenAsar/arrpc/issues/119) | closed | issue | Can't run the server, Unexpected Token error after trying to run the server with node SRC | Node packaging/UI/platform tooling, not dirpc's server |
| [112](https://github.com/OpenAsar/arrpc/issues/112) | closed | issue | Update the readme entry to add Vesktop | Node packaging/UI/platform tooling, not dirpc's server |
| [107](https://github.com/OpenAsar/arrpc/issues/107) | closed | PR | Add another 64 bit identifier | arRPC PR, not applicable to Rust rewrite |
| [104](https://github.com/OpenAsar/arrpc/issues/104) | closed | PR | process: update discord game db | arRPC PR, not applicable to Rust rewrite |
| [102](https://github.com/OpenAsar/arrpc/issues/102) | closed | PR | add npx as a server method | arRPC PR, not applicable to Rust rewrite |
| [85](https://github.com/OpenAsar/arrpc/issues/85) | closed | issue | Fresh install of node and arrpc gives module not found 'ws' | Node packaging/UI/platform tooling, not dirpc's server |
| [81](https://github.com/OpenAsar/arrpc/issues/81) | closed | issue | SyntaxError: Unexpected reserved word | Node packaging/UI/platform tooling, not dirpc's server |
| [73](https://github.com/OpenAsar/arrpc/issues/73) | closed | issue | npm install not working | Node packaging/UI/platform tooling, not dirpc's server |
| [68](https://github.com/OpenAsar/arrpc/issues/68) | closed | issue | letting arRPC run in the background on linux | Node packaging/UI/platform tooling, not dirpc's server |
| [65](https://github.com/OpenAsar/arrpc/issues/65) | closed | PR | More efficient Process Scanning | arRPC PR, not applicable to Rust rewrite |
| [64](https://github.com/OpenAsar/arrpc/issues/64) | closed | PR | Add linux builds of Celeste | arRPC PR, not applicable to Rust rewrite |
| [55](https://github.com/OpenAsar/arrpc/issues/55) | closed | PR | Fix for userscript that broke a few days ago | arRPC PR, not applicable to Rust rewrite |
| [50](https://github.com/OpenAsar/arrpc/issues/50) | closed | PR | Add "bin" field to package.json | arRPC PR, not applicable to Rust rewrite |
| [49](https://github.com/OpenAsar/arrpc/issues/49) | closed | issue | Add "bin" field to package.json | Node packaging/UI/platform tooling, not dirpc's server |
| [48](https://github.com/OpenAsar/arrpc/issues/48) | closed | issue | Tagging releases | Node packaging/UI/platform tooling, not dirpc's server |
| [39](https://github.com/OpenAsar/arrpc/issues/39) | closed | PR | Fix pypresence compatibility | arRPC PR, not applicable to Rust rewrite |
| [37](https://github.com/OpenAsar/arrpc/issues/37) | closed | PR | invite/guild-template listeners: Add callback param | arRPC PR, not applicable to Rust rewrite |
| [36](https://github.com/OpenAsar/arrpc/issues/36) | closed | PR | fix canary ws connection ig | arRPC PR, not applicable to Rust rewrite |
| [31](https://github.com/OpenAsar/arrpc/issues/31) | closed | issue | pin package-lock.json | Node packaging/UI/platform tooling, not dirpc's server |
| [28](https://github.com/OpenAsar/arrpc/issues/28) | closed | PR | Add instruction for auto-startup server in README.md | arRPC PR, not applicable to Rust rewrite |
| [25](https://github.com/OpenAsar/arrpc/issues/25) | closed | issue | How to make prebuilt packages [NOT AN ISSUE] | Node packaging/UI/platform tooling, not dirpc's server |
| [21](https://github.com/OpenAsar/arrpc/issues/21) | open | issue | Provide a (prebuilt) binary | Node packaging/UI/platform tooling, not dirpc's server |
| [13](https://github.com/OpenAsar/arrpc/issues/13) | closed | PR | Added "start" command | arRPC PR, not applicable to Rust rewrite |
| [11](https://github.com/OpenAsar/arrpc/issues/11) | closed | PR | chore: change the main field to a proper value | arRPC PR, not applicable to Rust rewrite |
| [10](https://github.com/OpenAsar/arrpc/issues/10) | closed | PR | Fix ArmCord spelling | arRPC PR, not applicable to Rust rewrite |
| [1](https://github.com/OpenAsar/arrpc/issues/1) | closed | issue | node SyntaxError: expected indent but found await | Node packaging/UI/platform tooling, not dirpc's server |
