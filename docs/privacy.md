# Privacy

PlayIsland is a Dynamic Island and a cosmetic lock screen for Windows. This page is the privacy policy for the Microsoft Store listing and for the GitHub build.

## What stays on this PC

- The PlayIsland password is a salted PBKDF2 hash in `%LOCALAPPDATA%\PlayIsland`.
- Face unlock uses the webcam only while it looks for you. The saved face (`face.dat`) and the pictures used to make it stay on this PC. They are not uploaded.
- Clipboard pins, reminders, notes and the teleprompter script stay on this PC, encrypted for your Windows user.
- Settings, wallpapers and logs stay in the PlayIsland folder on this PC.

PlayIsland has no account, no analytics and no tracking.

## Camera and face data

Face unlock is a 2D check on this PC. The camera opens when Face ID looks, and closes when it stops. A photo of you may open the cosmetic lock: it is not Windows Hello and it is not security. `Ctrl + Alt + Del` always works.

The face models ship with the app. Comparison happens on this PC. Face pictures and `face.dat` are not sent to PlayIsland, to the Store, or to any other server.

## What can leave this PC

These happen only when you use the matching feature:

- **Lyrics:** the title and artist of the song go to Better Lyrics, NetEase and LRCLIB.
- **Covers:** the title and artist go to Apple’s music search. The picture comes from Apple or Google.
- **Weather and air quality:** the place you chose, and what you type to find it, goes to Open-Meteo.
- **Translate:** the selected text goes to Google Translate.
- **Maps on a question card:** one small map from OpenStreetMap.
- **Google Calendar and Discord:** only if you set them up.
- **GitHub build updates:** once a day the GitHub build may ask GitHub for the latest version number. The Store build does not; the Microsoft Store updates it.

A reply to a notification goes through the app the message came from.

## Store and GitHub

The Store copy and the GitHub copy keep the same data on this PC. The Store copy does not unpack programs, does not ship the old setup scripts, and does not download updates from GitHub.

## Contact

Use **Settings → General → Report a problem**, or open an issue at [github.com/lamjs06/PlayIsland](https://github.com/lamjs06/PlayIsland/issues).
