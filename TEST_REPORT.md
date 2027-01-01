# Test report

1 January 2027, branch `wip`, build `2.1.1+202701011801`. One PC: Ryzen 7 250, RTX 5060, 16 GB, Windows 11 build 26300, 1920 x 1080 at 125 %, 144 Hz.
"Passed" means that it ran and the result was seen. Everything else is under "Not tested".

## Bugs

| Test | Result | Proof | Fix |
|---|---|---|---|
| All automatic tests | Passed: 203, 0 failed, 40 left out because they need an account, a device or to run alone | `cargo test --locked` | |
| Clippy, correctness and suspicious rules | No errors. 175 notes about `if` after `}` on one line, which is the style of this code | `cargo clippy --locked -- -A clippy::all -W clippy::correctness -W clippy::suspicious` | |
| Clippy, all rules | Clippy itself stops with a stack overflow after 291 warnings. It did the same with commit `d6e5fbb`, before this round | exit code 0xc00000fd | Not fixed |
| Every page in English and Chinese | Passed: 150 files each, main pages looked at | `--shots`, `PLAYISLAND_LANG=zh` | |
| Notch and pill end at the same height | Failed before: the notch was 4 px lower at 100 %. Passes now at 100, 125, 150 and 200 % | `the_notch_ends_where_the_pill_ends` | `fit` in `app.rs` |
| New shape without a restart | Passed | `the_tools_work_together` | |
| Settings keys against the app | Passed. Without the line that reads `shape` the test fails, as it should | `keys.rs` | |
| A chat message such as "can we video call later?" | Failed before: it counted as a ringing call, in English too. Passes now | `finds_the_caller_in_other_languages` | `call_line` in `sys.rs` |
| WhatsApp calls in Chinese and Malay | Passed with sample texts only | `call_window_in_other_languages`, `finds_the_caller_in_other_languages` | `sys.rs` |
| Padlock ball: Space twice, a song that ends, a call, a failed face, a password, all in the middle of a movement | Passed: no jump, right size at the end | `the_lock_waits_with_the_padlock_beside_it`, `padlock.png` | |
| Face ID after Win + L: not while somebody is there, again after 10 s without mouse and keys | Passed with a made-up clock and mouse, without the camera | `the_tools_work_together` | |
| Face turned to the side | The check gives 0.00 straight, 0.23 a little turned, 0.71 from the side, 0.00 with a tilted head; the limit is 0.45. Not tried with a real face | made-up points | `Turned` in `facecam.cs` |
| A PC without a battery | Failed before by reading the code: it got a made-up full battery. Not seen on such a PC | `power` in `app.rs` | Fixed |
| Broken settings file | Passed: put aside as `.bad`, the defaults count | island started with a broken `style.json` | |
| Folder with Chinese letters and a space | Passed for the data folder | island started there, no error in its log | |
| Install script | Failed before: it waited for the island for ever. Passes now | terminal | `rust/install.ps1` |

## Google Meet, on a test page with the same buttons

Chrome 159 in English and Edge 159 in Chinese. 10 presses of each button.

| Case | Chrome | Edge |
|---|---|---|
| Page in front | 20 of 20, 0.13 to 0.16 s | 20 of 20, 0.13 to 0.19 s |
| Behind another window | 20 of 20, 0.13 to 0.16 s, end works | 20 of 20, 0.13 to 0.20 s, end works |
| Another tab in front | Buttons go away, "open" brings the tab back in 0.5 s, end works | The same, 0.6 s |

**Real call, 1 January 2027, 17:47:** tried by the owner, who says all good. The log shows one call, begun and ended once.

Also passed in Chrome, with the microphone counted as in use: the page before you join is no call, and a closed Meet page ends the call although the microphone is still in use.

Found and fixed: in Edge the favourites button also has Ctrl + D and was taken for the microphone. Now only buttons inside the page count.

## Performance

CPU is a share of one core, release build, 60 s each. Idle, music and Meet were measured in a test program that runs beside the island, without the watchers for keys, mouse, Lenovo and Do Not Disturb and with a made-up song. So they are lower than in real use and cannot be compared directly with the table in `DECISIONS.md`. An agent was working all the time, so the installed island was never idle.

| State | Target | Result |
|---|---|---|
| Idle | under 0.5 %, GPU about 0 % | 0.44 % (two other runs: 0.55 % and 0.42 %). GPU not measured at rest |
| Music | under 6 % | 1.7 to 2.2 % |
| Agent working | under 4 % | 2.3 % in the test program; 3.4 % and 1.5 % GPU in the installed island |
| Meet call | under 2 % | 0.57 % for the island with a made-up call, plus 0.09 % for reading the test page |
| Microphone watch | | 1.1 to 1.7 ms every 2 s, about 0.07 %. Audio session events were not built, so they were not measured |
| Lock, picture wallpaper | under 1 % | Not measured yet |
| Lock, video wallpaper | report it | Not measured yet |
| After 2 hours | no growth | Measured now on this build, from 18:01 |

## Screens, simulated

| Test | Result |
|---|---|
| 1366x768, 1280x720, 1920x1080, 1920x1200, 2560x1440, 3440x1440, 3840x2160 and upright 1080x1920, each at 100, 125, 150, 175 and 200 % | Passed: size, place and mouse area (`the_pill_and_its_mouse_area_match_on_every_screen`) |
| Lock screen at 3440x1440 and 1080x1920 | Passed: pictures looked at. On the upright screen the English words about the recording go, the sign stays |
| No graphics card (WARP) | Passed for drawing every page, and the video wallpaper is refused while the picture stays (`no_card_leaves_the_picture`) |

## Not tested

- **Waits for the owner:** a real WhatsApp call, and the real lock: Win + L 20 times, sleep, restart, 5 wrong passwords, covered camera, crash and hang, Explorer, Wi-Fi and Bluetooth off and on, changes of scale, resolution and wallpaper while it runs, a start without internet.
- **Needs a real PC:** Intel and AMD graphics and switching between two cards, two screens, 60 Hz, no camera, no Bluetooth, no battery, Windows in Chinese, a standard user, a Windows user name in Chinese letters, a PC without ffmpeg, WacOS or Lenovo tools.
- **Windows 10:** not tested. The README says so.
