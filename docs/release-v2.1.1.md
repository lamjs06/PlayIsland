👉 Download PlayIsland.exe below — that is the only file you need.

**Lyrics in the island, and fixes for everybody whose PC is not like mine:** other screens, other graphics cards, no WacOS, no ffmpeg.

## Fixed

**The island has the right size on every screen.** Without the menu bar of WacOS it was too small, most of all on large screens. It also follows when you change the scale or the resolution.

**Clicks land.** The part that takes the mouse now lies exactly where you see the island.

**The red dot goes away.** It stayed when an app had crashed while it recorded the screen. The green camera dot also goes at once now, for example after Face ID.

**Earbuds show the right battery when they connect.** The message could say 100 % every time.

**Screen recording.** PlayIsland finds ffmpeg right after it is installed. If it is missing, one click on the message installs it. When a recording fails, the island says so.

**Fewer false virus warnings.** PlayIsland starts no hidden scripts any more. The old PowerShell version that still came along is gone.

**More:** damaged settings no longer stop PlayIsland, one part that fails no longer takes the others along, and files can be dragged to the island again after an install as administrator.

## New

**Always show lyrics.** The line that is sung now stands in the island while music plays, and a long line rolls along with the singer. It is off until you turn it on in Settings, Activities, Music and messages.

**Report a problem** in Settings, General. It copies the log without your name and opens the bug page. Nothing is sent by itself.

**A quiet message when a new version is out.** PlayIsland asks GitHub once a day and never downloads anything by itself. You can turn it off in Settings, General.

**The new name is everywhere.** The folder is now `%LOCALAPPDATA%\PlayIsland`. Your password, Face ID, settings, notes and pictures come along by themselves.

All changes: https://github.com/lamjs06/PlayIsland/blob/v2.1.1/WHATS_NEW.md

## Install

1. Download **PlayIsland.exe** below.
2. Open it. **It is not code-signed, so Windows SmartScreen will warn you.** Choose **More info**, then **Run anyway**.
3. Follow the welcome tour.

You need Windows 11, 64-bit. Face unlock, screen recording and video wallpapers also need ffmpeg; PlayIsland can install it for you. To update from 2.0 or 2.1, use Updates in Settings. From 1.8, download the file here and open it.

## Good to know

- Face unlock is for looks, not for security. It is a 2D check, so a photo of you may open it. Ctrl + Alt + Del always works, and your Windows password still protects your account.
- Tried on one PC only. The sizes for other screens are calculated and tested in code, not seen on real ones. If something looks wrong, please use Report a problem.
- Translate sends your text to Google Translate, only when you ask. No analytics, no tracking.

## 简体中文

**这次更新专为和我的电脑不一样的电脑而做：** 不同的屏幕、不同的显卡、没有 WacOS、没有 ffmpeg。

- **始终显示歌词（新）：** 播放音乐时，岛上显示当前歌词，较长的歌词会跟着歌声滚动。默认关闭，可在“设置 > 活动 > 音乐和消息”中打开。
- **岛的大小：** 在每种屏幕上都合适，更改缩放或分辨率后也会跟着调整。
- **点按有反应：** 响应鼠标的区域与你看到的岛完全一致。
- **红点会消失：** 以前应用在录屏时崩溃，红点会一直留着。摄像头关闭后，绿点现在也会马上消失。
- **耳机电量：** 连接时的提示现在显示正确的电量，以前可能总是显示 100 %。
- **录屏：** 安装 ffmpeg 后马上就能找到。没有安装时，点按提示即可安装。录屏失败时，岛会告诉你。
- **更稳定：** 设置文件损坏时会使用默认设置继续运行，某个部分出错不再影响其他部分。
- **更少的病毒误报：** 不再启动任何隐藏脚本，旧的 PowerShell 版本已移除。
- **新名称：** 文件夹现在是 `%LOCALAPPDATA%\PlayIsland`，密码、Face ID、设置、备忘录和图片会自动迁移。
- **报告问题：** 在“设置 > 通用”中，拷贝去掉你名字的日志并打开问题页面，不会自动发送。
- **新版本提示：** 每天向 GitHub 查询一次，绝不会自动下载，可以关闭。

安装：下载 PlayIsland.exe 并打开。文件尚未签名，Windows SmartScreen 会发出警告：请选择“更多信息”，再选择“仍要运行”。

人脸解锁只是外观功能，不是安全功能：照片也可能解锁。

## SHA-256

```
CHECKSUMS
```
