# Next big version

Not released yet. The island and the lock screen follow the real Mac more closely now, measured from recordings.

## New
- **Pull down, right click, press and hold.** You choose what each one opens, for example notes, the timer, a screen recording or a voice recording. Settings, Activities, Quick access.
- **Pinned tools.** Press and hold the island for a row of up to seven tools you choose.
- **Voice recording.** Its card opens with the sound, the time and a stop button. Saved to Music, Voice Recordings.
- **Pull down and ask anything.** A large field follows your hand. Write, or press the microphone and speak: a glass ball listens and shows the words, the island thinks, and the answer drops out as a tall card of glass. From there you can ask on, copy or close it.
- **Cards for the weather, a place, the time and a reminder.** "Weather in Tokyo on Friday", "Where is the Eiffel Tower", "What time is it in London", "Remind me at 5 pm to call Sam". These need no AI and no key.
- **Choose who answers.** Settings, Activities, Ask AI: Claude Code, Gemini or OpenRouter with a free key, Ollama on your own PC, or any AI with the chat of OpenAI. The key is kept encrypted on your PC. Windows does the listening and sends the sound to Microsoft for it, only while the ball is there.
- **Quick note.** The same field can write into your notes instead: Settings, Activities, Quick access, Pull down.
- Fixed: "Notch" in Settings, Dynamic Island, Island shape did nothing (issue 10). The island now hangs at the top edge like the notch of a MacBook.
- Fixed: PlayIsland did not start on Windows N, which comes without the media parts.
- Fixed: on a Windows that prefers Chinese but has no Chinese language pack, the installer showed empty boxes. It now speaks English there.
- Fixed: the mouse pointer stays visible on everything larger than the small island, such as a Quick Share request. Only the small island at rest hides it.
- Fixed: the island did not start when you closed the welcome half way.
- Better: large pages are sharp and complete on 4K screens with 200 % and more.
- **Settings button** on the widgets page of the island.
- **Real glass in recordings.** Record with the island (Ctrl + Alt + R) and the video shows the glass. For OBS and other recorders: Settings, Activities, Screen recording, Island in other recorders.
- Better: the answer card shrinks back into the pill, all the way to its size.
- **Ask Claude with a key.** Ctrl + Alt + J opens the same field. It uses the Claude Code on your PC and your own account. PlayIsland keeps no key.
- **Quick Share asks in the island.** You see the phone and its PIN, and can accept or decline there. If the button cannot be pressed, Quick Share opens.
- **Google Meet in the island.** In Chrome and Edge the island shows how long your call runs. Click it to turn the microphone and the camera on or off, to end the call, or to bring Meet to the front. The buttons show what is really on, also when you change it in Meet. While another tab is in front, only "open" is there.
- **Do Not Disturb.** While Windows is silent, messages do not open. Calls, timers and a low battery still show. You can turn this off.
- **Six colours for the keyboard light** (Lenovo Legion): click one on the keyboard page.
- The line that is sung now stands on the music card of the lock screen.

## Changed
- **Short messages are short.** A sign and one word, as wide as on the Mac. The input language shows only its code.
- **The camera and microphone dot stays in one place** right of the camera, whatever the island does.
- Point at the island and it leans toward the pointer and takes it in. It comes out again when you leave.
- One thing makes room for the next through the small island, and faster.
- **Lock screen:** the island shows a padlock. While something runs, the padlock moves into a small ball beside it, and the pill shows what runs: a recording, a timer, music or a download, never a name, a title or a message. When Face ID looks for you, the ball flows into the pill.
- **Calmer Face ID:** after Win + L it waits until you have been away and come back, so it does not open again at once. It stops after 3 seconds when nobody is there, and a face far away or turned to the side does not open the lock. A click on the island or Space still starts it at any time.
- A ringing call shows on the lock screen as "Incoming call", without the name. After your password the lock fades in 0.2 seconds.
- **Signs at the top right of the lock screen,** as large as in the menu bar: a recording of the screen, the input language, the battery and the Wi-Fi. Each one shows only while it is true.
- The small facts at rest (date, weather) are off until you turn them on in Settings, Activities, Music and messages.

## Fixed
- The keyboard light page could only show one profile.
- Messages with a line break in their title were cut off at the top.
- The notch ends at the same height as the floating pill, and a new shape counts at once.
- Calls in WhatsApp were only recognised in English. Now Chinese and Malay work too, and other languages by the shape of the call window.
- A PC without a battery could show a full battery.

# 下一个大版本

尚未发布。灵动岛和锁屏现在更接近真实的 Mac，尺寸和动画都从录像中测量。

## 新功能
- **下拉、右键、长按。** 你可以选择每个手势打开什么，例如备忘录、计时器、录屏或录音。设置 → 活动 → 快捷操作。
- **固定的工具。** 长按灵动岛，会出现一排你选的工具，最多七个。
- **录音。** 卡片上有声音、时间和停止按钮。保存在“音乐”里的 Voice Recordings。
- **下拉提问。** 可以打字，也可以按麦克风说话。天气、地点、时间和提醒不需要 AI。
- **选择由谁回答。** Claude Code、Gemini、OpenRouter、自己电脑上的 Ollama，或任何兼容 OpenAI 的服务。密钥加密保存在你的电脑上。
- **Google Meet。** 在 Chrome 和 Edge 里，灵动岛显示通话时间。点开后可以开关麦克风和摄像头、结束通话或打开 Meet。按钮显示真实状态。如果前面是另一个标签页，就只有“打开”。
- **快速分享在灵动岛里询问。** 你会看到手机名称和 PIN，可以直接接受或拒绝。
- **勿扰模式。** Windows 静音时，消息不会弹出。通话、计时器和低电量仍会显示。可以关闭。
- **联想 Legion 的键盘灯**可以选六种颜色。
- 锁屏的音乐卡片显示正在唱的歌词。

## 变化
- **锁屏：** 灵动岛里有一把小锁。有活动时，小锁移到旁边的小球里，灵动岛显示正在进行的事：录屏、计时器、音乐或下载，不显示姓名、标题或消息。面容 ID 找你时，小球流入灵动岛。来电只显示“来电”，没有姓名。
- **更安静的面容 ID：** 按 Win + L 后，要等你离开再回来才会扫描，不会马上又解锁。没有人时 3 秒后停止。太远或侧着的脸不会解锁。点击灵动岛或按空格键可以随时开始。
- **锁屏右上角的图标**和菜单栏一样大： 正在录屏、输入法、电池和 Wi-Fi，只显示真实状态。
- 短消息更短，只有一个图标和一个词。
- 摄像头和麦克风的圆点固定在同一个位置。
- 休息时的小信息（日期、天气）默认关闭，可以在设置里打开。

## 修复
- 设置里的“刘海”形状以前没有作用（issue 10）。现在它贴住顶部边缘，底部和悬浮胶囊一样高，并且立即生效。
- WhatsApp 来电以前只认识英文。现在也支持中文和马来文，其他语言按窗口的形状识别。
- 没有电池的电脑可能会显示满电。
- 键盘灯页面以前只能显示一个配置。
- PlayIsland 在没有媒体组件的 Windows N 上可以启动了。

# What is new in PlayIsland 2.1.1

This update is for everybody whose PC is not like mine: other screens, other graphics cards, no WacOS, no ffmpeg.

## Fixed
- **The island has the right size on every screen.** Without the menu bar of WacOS it was too small, most of all on large screens. It also follows at once when you change the scale or the resolution. On wide and upright screens the cards of the lock screen keep their shape.
- **Clicks land.** The part that takes the mouse now lies exactly where you see the island, also when another program puts its bar at the top.
- **The red dot goes away.** It stayed when an app had crashed while it recorded the screen. The same goes for the camera, microphone and location dots.
- **The green dot goes as soon as the camera is off.** After Face ID it could stay until another program looked for a camera.
- **The message when earbuds connect shows the right battery.** It could say 100 % every time, an old number of Windows. It now has the number of the battery page.
- **Screen recording.** PlayIsland finds ffmpeg right after it is installed. If it is missing, click the message and PlayIsland installs it. When a recording cannot start or stops by itself, the island says so.
- **Fewer false virus warnings.** PlayIsland starts no hidden scripts any more: the old PowerShell version that still came along is gone, and what it did is now part of the program. Every file also says what it is and who made it.
- You can drag files and folders to the island again after an install or update that ran as administrator.
- An open Settings window no longer stops an update halfway.
- Damaged settings no longer stop PlayIsland. It keeps the old file, starts with the defaults and goes on.
- One part that fails, such as Bluetooth or the weather, no longer takes the others along, and it does not repeat its error all the time.
- After a crash PlayIsland waits a little longer before each new start, and stops trying after five.

## New
- **Always show lyrics.** The line that is sung now stands in the pill while music plays. A long line rolls along with the singer. When nobody sings, you see the usual music pill. It is off until you turn it on in Settings, Activities, Music and messages.
- **Report a problem** in Settings, General: copies the log without your name and opens the bug page. Nothing is sent by itself.
- **A quiet message when a new version is out.** PlayIsland asks GitHub once a day. It never downloads anything by itself. You can turn it off in Settings, General.

## Good to know
- The old name FakeLock is gone from your PC. The folder is now `%LOCALAPPDATA%\PlayIsland`, and the program is `PlayIslandCore.exe`. Your password, Face ID, settings, notes and pictures come along, and so does Start with Windows. The old folder is deleted only after everything was copied and checked.
- If Claude Code or Copilot talk to the island, the path in their settings is changed for you. The old file stays beside it.
- Windows may ask once more whether PlayIsland may use the network for BitChord.

# PlayIsland 2.1.1 新功能

这次更新是为了那些和我的电脑不一样的电脑：不同的屏幕、不同的显卡、没有 WacOS、没有 ffmpeg。

## 修复
- **岛在每种屏幕上都有合适的大小。** 以前没有 WacOS 菜单栏时岛会太小，在大屏幕上尤其明显。更改缩放或分辨率后，岛也会立即调整。在超宽屏和竖屏上，锁屏卡片也会保持原来的形状。
- **点按有反应了。** 响应鼠标的区域现在与你看到的岛完全一致，即使其他程序在屏幕顶部放了工具栏也一样。
- **红点会消失。** 以前应用在录屏时崩溃，红点会一直留着。摄像头、麦克风和定位的圆点也一样修好了。
- **摄像头关闭后，绿点会马上消失。** 以前使用 Face ID 后，绿点可能一直留着，直到其他程序访问摄像头。
- **耳机连接时的提示显示正确的电量。** 以前可能总是显示 100 %，那是 Windows 的旧数值。现在与电池页面的数字一致。
- **录屏。** 安装 ffmpeg 后，PlayIsland 马上就能找到它。如果没有安装，点按提示即可安装。录屏无法开始或自行停止时，岛会告诉你。
- **更少的病毒误报。** PlayIsland 不再启动任何隐藏脚本：一直随附的旧 PowerShell 版本已移除，其功能已直接写入程序。每个文件也都注明了名称和作者。
- 以管理员身份安装或更新后，又可以把文件和文件夹拖到岛上了。
- 更新时即使设置窗口还开着，也不会中途停止。
- 设置文件损坏时，PlayIsland 不再无法启动。它会保留旧文件，并使用默认设置继续运行。
- 某个部分出错时（例如蓝牙或天气），不会再影响其他部分，也不会不停地重复报错。
- 崩溃后，PlayIsland 每次重新启动前会多等一会儿，五次之后不再尝试。

## 新功能
- **始终显示歌词。** 播放音乐时，当前歌词会显示在小胶囊里，较长的歌词会跟着歌声滚动。没有人唱时显示普通的音乐样式。默认关闭，可在“设置 > 活动 > 音乐和消息”中打开。
- **报告问题**（设置 > 通用）：拷贝去掉你名字的日志，并打开问题页面。不会自动发送任何内容。
- **有新版本时的安静提示。** PlayIsland 每天向 GitHub 查询一次，绝不会自动下载。可以在“设置 > 通用”中关闭。

## 说明
- 旧名称 FakeLock 已从你的电脑上移除。文件夹现在是 `%LOCALAPPDATA%\PlayIsland`，程序是 `PlayIslandCore.exe`。密码、Face ID、设置、备忘录和图片都会一起迁移，“随 Windows 启动”也会保留。只有在全部内容复制并核对之后，才会删除旧文件夹。
- 如果 Claude Code 或 Copilot 会与岛通信，它们设置中的路径会自动更改，旧文件会保留在旁边。
- Windows 可能会再询问一次是否允许 PlayIsland 为 BitChord 使用网络。

# What is new in PlayIsland 2.1

Inspired by Dynamic Island; not affiliated with Apple.

## The big things
- **The lock screen is real liquid glass.** The clock lets your wallpaper through and bends it at its edge, also over a video. Six clock styles, a weight slider and coloured glass.
- **Drag to uninstall.** Drop an app on the island. It closes what still runs, asks first, and starts the app's own uninstaller. A plain folder goes to the Recycle Bin, and Put Back returns it. Windows folders are refused.
- **Tools in the island.** Translate, Text Capture, Notes, Teleprompter, KeyWipe, Breather, System Stats, and Focus and Break.
- **English and 简体中文.** Choose on the first page of the new welcome tour, or later in Settings.
- **Buttons of soft glass.** They swell under the pointer, stretch when you pull them and spring back.
- **Your own Home page.** Up to four widgets, in the size and order you like.
- **Answer from the island.** Rest the pointer on a notification and write back, if the app allows it.

## Also new
- The clipboard keeps your last 24 copies, sorted by kind.
- The shelf shows a preview, the name and the size of every file. Drop a file on Shelf or on Quick Share.
- When Quick Share brings a file, the island shows it for six seconds.
- Settings is redesigned, with a live island at the top and wallpaper folders for the lock screen.
- An evening reminder for your Duolingo lesson. It is off until you turn it on in Settings, Activities.
- Playing Next works with BitChord.

## Fixed
- The camera and microphone dot, and WhatsApp and Discord calls, work again on Windows 11 26H2.
- Downloads of Chrome and Edge show in every folder, with the right percentage.
- The island no longer gets stuck after a full-screen window or under the menu bar of WacOS.
- Quick Share stays in front until it is done.
- A power cut while the password is saved can no longer leave a lock that opens with any key.

## Safer
- The password has a much stronger hash. Notes, the teleprompter script and Discord keys are encrypted for your Windows user.
- After three wrong passwords the lock waits a little before the next try.

# PlayIsland 2.1 新功能

灵感来自 Dynamic Island，与 Apple 无关。

## 主要新功能
- **锁屏采用真正的液态玻璃。** 时钟会透出壁纸，并在边缘产生折射，视频壁纸也一样。六种时钟样式，可调粗细，可选彩色玻璃。
- **拖动即可卸载。** 把应用拖到岛上。它会先询问你，关闭仍在运行的程序，再启动应用自带的卸载程序。普通文件夹会移到回收站，可以放回原处。Windows 文件夹会被拒绝。
- **岛上的工具。** 翻译、文字识别、备忘录、提词器、清洁模式、休息提醒、系统状态，以及专注和休息计时。
- **English 和简体中文。** 在全新欢迎导览的第一页选择，之后也可以在设置中更改。
- **柔软的玻璃按钮。** 指针按下时会鼓起，拉动时会伸展，松开后弹回。
- **你自己的主页。** 最多四个小组件，大小和顺序由你决定。
- **在岛上回复。** 把指针停在通知上就能回复（需要该应用支持）。

## 其他新功能
- 剪贴板保留最近 24 次复制，并按类型分类。
- 文件架显示每个文件的预览、名称和大小。可以把文件拖到文件架或快速分享。
- 快速分享收到文件时，岛会显示该文件六秒。
- 设置全新设计，顶部有实时的岛，锁屏支持壁纸文件夹。
- 每晚提醒你完成 Duolingo 课程。默认关闭，可在“设置 → 活动”中打开。
- “接下来播放”支持 BitChord。

## 修复
- 在 Windows 11 26H2 上，摄像头和麦克风指示点以及 WhatsApp、Discord 通话恢复正常。
- Chrome 和 Edge 的下载在任何文件夹中都会显示，百分比也正确。
- 全屏窗口之后，或在 WacOS 菜单栏下方时，岛不再卡住。
- 快速分享在完成之前会一直显示在最前面。
- 保存密码时断电，不会再导致按任意键就能解锁。

## 更安全
- 密码使用更强的哈希。备忘录、提词器文稿和 Discord 密钥会为你的 Windows 用户加密。
- 连续输错三次密码后，锁屏会稍等片刻才能再试。

# Every change in 2.1

- New: the island in liquid glass. Every page is black on top and melts into clear glass with a fine line of light at the bottom.
- New: Tools has a new page: round tools, and four capsules that say whether they are on.
- Better: Notes has a yellow of its own, Translate a turquoise.
- Better: Breather is calm. A flower that opens as your day fills up, the next break in large numbers, and three small rings.
- New: buttons are soft liquid glass. A button swells and glows under the finger, stretches like rubber when you pull it, melts into the button beside it and springs back. Pull it far away and let go: nothing happens. When a button changes, for example Record to Stop, its words and its colour blur into the new ones.
- New: one family of 132 solid signs with round corners for the island, the lock screen and Settings. Many do a little of what they stand for when the mouse comes: the bin opens, the bell swings, the gear turns.
- New: Duolingo, off until you turn it on in Settings, Activities. From the evening on a small pill shows how long the day still is, until you press Done today. It becomes a small ball when something else runs, and it has a card on the lock screen. The figure is Pip, or pictures of your own from a folder. The time and a preview are there too.
- New: Settings is sorted. Short rows, the explanations behind a small info button, and the long lists as groups with their own page.
- Fixed: with WacOS the island sometimes did not react to the mouse until a message came, because the menu bar lay over it.
- New: a way back. On every page of Tools the sign of Tools in the tab bar turns into an arrow.
- Better: Tools is the second tab now, the batteries the third, then the clipboard, and the shelf is last, because a dragged file opens it anyway.
- New: a battery page with a ring for the PC, the earbuds, their case and the mouse. It is always there. While your earbuds are connected, a sign for their sound mode joins it in the tab bar.
- Better: on the slider for the sound mode the icons stay where they are and turn blue under the glass.
- Better: a new reminder is written on the page of the timer. Its three signs stay, so one press leads back to Focus or Break.
- Better: a button you pull moves and stretches much less, and never tilts. A button that changes its word blurs into the new one and swells for a moment.
- Better: the island no longer gives its memory back while you use it, which could make it slow after the Home editor or a full-screen app.
- Better: a file dragged from the shelf no longer holds up the island until the other program has taken it.
- New: when Quick Share brings a file, the island opens and shows its picture, name and size for six seconds. A click shows it in its folder.
- Fixed: Quick Share stays in front until it is done. Claude, a song or a message no longer pushes it away.
- Better: the timer page. Focus, Break and Reminders are three signs on one glass bar, the time stands beside them, and one large button starts it.
- Better: all buttons and sets of choices are larger (28 pt) with larger words; the pages grew only a little.
- Better: the Claude page shows only its steps, over the whole width. The box in the corner is gone. The monster in the pill has the same margin as the number.
- New: Uninstall. Drag an app, a shortcut or a folder to the island and let it go on Uninstall. It shows what still runs from it and ends it: first it asks the program to close, so you can save. An app is removed by its own uninstaller. A folder goes to the Recycle Bin, and Put Back returns it. Folders of Windows and your own main folders are refused. Turn it off in Settings, Activities.
- New: the clipboard page is tidy. Every card is built the same: what you copied, and below it the app and the time. Links, colours, pictures and code have their own look. Choose All, Colors, Links, Images or Code above the cards, and turn the wheel over them to see older ones: three cards stand in front, the others wait as thin strips at the side and open as they come. It keeps the last 24. The buttons of a card appear under the mouse.
- Better: one family of solid white signs in the island. Blue means chosen or on, red means stop.
- Better: every button in a page is real glass. It bends the desktop behind it where the page is clear, and its own words while you press it.
- New: the shelf shows a preview, the name and the size of every file. Press a file to choose it, press twice to open it, or take a single one off with its x. Quick Share, the bin and dragging work on the chosen files.
- New: the signs move while a file hangs over them: the bin opens its lid, the rings of Quick Share go out, a sheet drops into the shelf. The places have the same margin on every side.
- Better: Claude is the monster of Claude Code again. It walks while it works.
- Better: with Animation effects off in Windows the island changes at once, without growing and sliding.
- New: the island writes "hello" once after you sign in to Windows. Turn it off in Settings.
- New: the first page of the welcome tour asks for English or Simplified Chinese. The island writes hello or 你好 by hand as you switch. Continue starts the opening animation, and Back returns to the languages. You can change the language later in Settings, General.
- New: Settings is redesigned. One black island stands at the top and shows what the page is about: point at an activity and the island plays it, change the height and it grows. Plain colours, no gradients. Long explanations open with the small i.
- New: wallpaper folders for the lock screen. Add a folder in Settings, Lock Screen: every picture and video in it is shown, and one click puts it on the lock. Your files stay where they are. Videos can be .mov too. A 240 fps video gets one 60 fps copy, made without loss and replaced by the next pick.
- Better: the lock screen in Settings is a small display on its own blurred wallpaper. It gets smaller as you scroll, and a new wallpaper fades in. The top of every page ends softly, without a line, and the island glides from page to page.
- Better: every row of choices in Settings is one glass bar, like in the Home editor. Drag the drop or click a word.
- New: the clock of the lock screen is real liquid glass: it lets the wallpaper through, bends it at the edge and adds light instead of white. It follows a video wallpaper.
- Better: the password box of the lock is made of the same glass, with a caret and your letters from the left. The line below takes a light colour from the wallpaper.
- Fixed: Space hides everything while it looks for your face, the cards and the status row too. Only the Face ID sign stays.
- New: Clock in Settings, Lock Screen: six styles (Classic with softly rounded corners, Rounded, Stencil, Serif, Slab, Rail), a weight slider, coloured glass, and the large clock can be turned off. The date takes a light colour from the wallpaper.
- New: your own Home page. Up to four widgets: now playing, calendar, focus timer, notes, system stats, breather, files, tools. Open the grid in the island and press Edit Home.
- New: notifications show the sender, the message and the picture for 5 seconds. Rest the pointer on one to answer, if the app allows it. Click it to open the app.
- New: drag a file to the island and let it go on Shelf or on Quick Share. The island shows the progress, then the name and the picture of the file.
- New tools: Teleprompter, Translate (Ctrl + Alt + T, with Google Translate), Text Capture (Ctrl + Alt + O), Notes, KeyWipe, Breather, System Stats, and Focus and Break in the timer. Each can be turned off in Settings, Activities.
- New: pages of the island are slightly larger (105 %). Settings, Dynamic Island, Page size changes them (100 to 170 %). No page can be cut off at the sides any more.
- New: the Home editor shows your wallpaper, four places, three widths for every widget, a gallery with a search and ready-made pages. Its tabs, its buttons and the handle of a widget are real liquid glass.
- New: Focus and Break, the languages, the cleaning time and Plain / MD are sets of choices with a drop of glass. Click one or drag the drop.
- New: the bottom of an open page melts into real glass that bends the windows behind it. Settings, Dynamic Island, Bend the desktop turns it off. The island is in your screenshots (PrintScreen, Win + Shift + S, Ctrl or Win + Shift + 3, 4 or 5). Other screen recorders do not see it while a page is open.
- New: Liquid glass in Settings, Dynamic Island turns all glass off. A soft blur takes its place.
- Better: the lock screen always shows the Playing Next button. Without a list the page says why, for example that BitChord is not paired yet.
- New: Text Capture can show and copy the text as Markdown. Its Copy button floats over the text on a soft blur.
- New: the Teleprompter shows how many words and minutes your script has, and greys out the lines you have read.
- New: Breather shows the next break and your day as three rings. A break asks with two equal buttons, Snooze (5 minutes) and Done. One button pauses all breaks.
- New: Playing Next works with BitChord. Press Connect in Settings, Lock Screen, Music, then choose PlayIsland in BitChord. Both show the same number.
- Better: the lock screen looks up a large cover when the player gives only a small one (BitChord list first, then Apple's music search). It also finds the cover when your version of the song has another length.
- New: three pages in the welcome tour for new users. After an update Settings shows only what is new.
- Fixed: the island could stay stuck after a full-screen window (such as the Home editor) had covered it.
- New: click the cover of a song to open its music app. Lines of the lyrics that are not sung are out of focus.
- Fixed: Continue and the languages on the first page did not take clicks.
- New: Chinese text uses PingFang if the PC has it, and Microsoft YaHei if not.
- Better: pills (not volume and brightness) keep their middle free, as if a small camera sat there: the icon is on the left, the value on the right. Pages and tall messages keep the same margin on all sides.
- Fixed: the camera and microphone dot works again on Windows 11 26H2. That version no longer writes the use of both to the registry, so the island now asks the camera and sound systems. This also finds WhatsApp and Discord calls again.
- Fixed: Chrome and Edge downloads show on the island when the browser saves to another folder than Downloads. The percentage works again, and a cancelled download no longer says Downloaded.
- Better: the password is stored with a much stronger hash (PBKDF2-SHA256, 600,000 rounds). An old one is renewed the next time you type the right password. If you go back to 2.0 after that, set the password again there.
- New: after three wrong passwords the lock waits before the next try, 2 seconds longer each time and 30 at most. Face ID never waits. A restart of PlayIsland starts the count again: this keeps a curious friend out, it is no real protection.
- Better: notes, the teleprompter script and the Discord secret and token are encrypted for your Windows user. Old files are changed over when PlayIsland starts. An empty or locked file never costs you the text.
- Better: Uninstall says when a folder holds app data, and when a folder is part of an app that goes as a whole. It leaves Windows folders on every drive and the folders of other users alone, never ends services, and counts what is already in the Recycle Bin. If the uninstaller of an app does not work, it says so before its folder goes. When an uninstaller closes and the app is still listed, it tells you instead of waiting on.
- Better: Replace in Translate pastes only where the text came from, and says so if it cannot. It is not offered for a text you changed or one longer than 4,500 letters. Text or a picture that was on your clipboard before comes back, also when it takes long. Files and copies of a password manager cannot be put back.
- Better: the black screen of KeyWipe goes when its time is up, even if PlayIsland hangs.
- Fixed: a power cut while the password is saved can no longer leave an empty password file, which opened the lock with any key. If the file is ever damaged, the lock says so and no password opens it: press Ctrl + Alt + Del, end FakeLockR.exe in the Task Manager, open Settings and set a new password. It does not ask for the old one.
- Fixed: Text Capture reads only pictures from a screenshot program, not any picture you copy.

# What is new in PlayIsland 2.0 (before: FakeLock)

Compared with version 1.8, the PowerShell app. "New" was not there before. "Better" was there and is redrawn or extended.
"Not tested" means it is built, but was never tried with the real thing.

## Liquid glass
- New: real glass on the lock cards, password box and buttons. It bends the wallpaper behind it.
- New: cards that come close melt into each other.
- New: glass knobs on the song, volume and lyrics / queue sliders. They swell when held and settle back to white.
- New: the "..." menu pours out of its button and back.
- New: buttons swell and wobble when clicked.
- New: frosted clock. It takes the colours of the wallpaper behind it.

## Lock screen
- New: status row with battery, air quality, weather and sunset.
- New: artwork page with the cover over the whole screen, drifting slowly, and a small clock.
- New: Playing Next queue, shuffle and repeat (the queue works with ytm-rs only).
- New: song menu to open the music app and to choose the speaker.
- New: four or more cards fold into a stack. The wheel opens them one by one.
- New: Focus and Stay Awake cards.
- New: earbuds card with battery (not tested).
- New: the island shows the sound mode of Galaxy Buds (ANC, Ambient, Adaptive, off) when they connect and when you switch it, with a small animated icon for each.
- New: the headphones tab shows the battery of the left bud, the right bud and the case.
- New, not yet tested on real buds: sound mode and batteries of Redmi, Xiaomi and Soundcore earbuds.
- New: the battery of a Logitech wireless mouse on the lock screen and in the headphones tab, with one warning at 20 % (tested with a G304 only).
- New: while nothing runs the island shows one icon and one short value, a new one every minute: date, weather or rain, sunset, next event, a low battery.
- New: the calendar page lists coming events below today. Press a date to see its events, press it again to go back; the arrows turn the month.
- Fixed: a WhatsApp call that rings in its own window, without a notification, now shows on the island.
- New: two minutes before a calendar event with a Google Meet, Zoom or Teams link, one click on the island joins it.
- New: a login code in a notification can be copied with one click. The island never shows the digits, and no clipboard history keeps them.
- New: reminders. Press Ctrl + Alt + M, or the bell on the timer page, and write "call mom 6pm". They survive a restart.
- New: pin up to two texts on the clipboard page. Open a copied link, or show it as a QR code for your phone.
- New: the island says when an app does not respond, and can close it.
- New: "No internet" when Wi-Fi is still connected but the internet is gone, and "Back online".
- New, off by default: a reminder to take a break after 50 minutes.
- New: a clipboard tab with your last six copies, and a pill for a low battery.
- New: the dot also shows screen recording by other apps (red) and location (blue). Google Calendar can be connected in Settings.
- New: a headphones tab in the island with a glass slider that changes the mode of the buds. Not while Samsung's Galaxy Buds app on the PC holds the channel.
- New: Claude's permission requests can be allowed or denied after Face ID. Needs `FakeLockR.exe --approve on` (not tested).
- New: the Windows sign-in picture follows the wallpaper.
- Better: lyrics beside the artwork, now word by word when the song has the timing.
- Better: the digits of the clock roll.

## Music players
- Works with every player that shows up in the Windows media controls: Spotify, YouTube Music, browsers, Apple Music and more.
- New: "Open Spotify" and the like, also for browsers, web apps and Store apps.
- New: two players at once no longer mix up their buttons. Frames around covers and "(Official Video)" in names are removed.
- Playing Next: ytm-rs only. No other player tells Windows its list. (Spotify and Apple Music: not tested.)

## Dynamic Island
- New: opens into pages with a tab bar: home, tray, tools. A glass drop slides between the tabs and can be dragged. The wheel switches tabs too. All three are one size.
- New: open pages turn into clear glass at the bottom and darken over a bright screen, so text stays readable.
- New: file tray. Drop files on the island and keep them there, or send them with Quick Share.
- New: tools page: timer, Focus 25, Awake, Record, Calendar, Lock.
- New: calendar with day list, month and new event. Google Calendar needs your private link in `calendar.txt` (not tested).
- New: agent page with the steps, the changed file with added and removed lines, and usage limits for Copilot and Antigravity.
- New: call island for Discord and WhatsApp (not tested; Discord mute and leave need `discord.json`).
- New: segmented volume bar and a cover that flips when the song changes.
- Better: one shape that morphs between everything, with bouncy springs.
- Better: notifications show the app's icon and name.

## Settings
- New: liquid glass look with see-through cards.
- New: a glass drop moves the switches, sliders, sidebar and choices. Buttons swell and wobble.
- New: the drop in the sidebar, fonts, thickness, clock colours and password box styles can be dragged with the mouse.

## Kept from the old app
- Face ID, its setup that grows out of the island, and unlock at once or wait for a key.
- Side balls, recorder, timer ruler, clipboard, Quick Share, download and copy progress, Fn key messages, video wallpaper.

## Speed and safety
| | Version 1.8 | Now |
|---|---|---|
| Start of the program to lock on screen | 12 to 18 s | 0.2 to 0.4 s |
| Lock screen, share of one processor core | 61 % (may include the camera) | about 3 % with glass, without the camera |
| Lock screen, memory | 478 MB | 250 to 335 MB with glass |
| Moving | 104 fps average | 144 fps, 6 of 847 frames late |

- If the app crashes it closes and starts again, so the lock can never stay stuck on the screen.
- If the glass engine fails, the cards turn black and the lock keeps working.

## New name, new start
- New: the app is called PlayIsland and has a new icon. Password, face and settings of FakeLock stay.
- New: a clean welcome tour with an Auto / Light / Dark glass slider in the corner (also changes Settings), six short animated pages. The island page is a film of the real island and its glass drop. Again any time from Settings > Get started.
- New: on Windows without a menu bar the island can slide away while a window is under it (off by default, asked in the tour), and comes back for news or when the mouse rests at the top edge.

## For other PCs
- The download holds the Rust app; it needs no extra Microsoft runtime. Version 2.0.0.
- Weather follows the city from Settings > Lock Screen. Without a city it is off.
- New: screen recordings have sound, the one your speakers play. A switch in Settings turns it off.
- Recording works with NVIDIA, AMD and Intel graphics, or with the processor alone (Intel not tested).
- Face ID takes the first camera when none is chosen.
- A new screen scale is used at once. The lock was drawn at six screen sizes from 1024x768 to 3840x2160 and 3440x1440.
- Phones no longer show "Connected". Wi-Fi messages wait while Quick Share runs.
