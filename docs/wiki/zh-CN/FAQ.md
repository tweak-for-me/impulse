## 关于 Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse 怎么工作？它是 Wand 的补丁吗？</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

不是。Impulse 是独立应用，不会打补丁或修改 Wand，不装 Wand 应用也能用。

Impulse 自己不做修改器，它只是运行别人做好的修改器，并提供修改项列表、快捷键、悬浮窗和地图。修改器来自两个相互独立的来源：

- **Wand 修改器** 来自 Wand 的在线目录。Impulse 登录你的 Wand 账号，下载对应游戏的修改器并运行。
- **CE 修改表** 是你自己查找并导入的 `.CT` 文件。Impulse 通过你电脑上安装的 Cheat Engine 来运行它们。

无论哪种方式，修改器都会加载到正在运行的游戏里，修改内存中的生命值或体力等数值。关掉其中一个来源，只有它的修改器会消失，另一个不受影响。

</details>

<details>
<summary>这合法吗？你们会打补丁或破解吗？</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

不打补丁，也不破解。Impulse 不修改任何文件，只是替你自己的账号完成官方客户端所做的事。这是一个独立项目，与任何发行商无关。以上不构成法律建议。

</details>

<details>
<summary>Linux 上能运行 Impulse 吗？</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

可以，目前处于试验阶段，需要通过 Steam 和 Proton 运行。[Linux 指南](Linux.md)介绍了如何通过 Steam 启动以及附加到已运行的游戏。

</details>

<details>
<summary>有时间限制或付费版吗？</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

没有。Impulse 没有时长限制，也没有付费功能。游戏和修改器提供方则各有自己的要求。

</details>

<details>
<summary>我需要 Wand 应用或 Wand 账号吗？</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

不需要 Wand 应用。只有使用 Wand 修改器时才需要 Wand 账号。

这里的“Wand”可能指三种不同的东西：

| | 需要吗？ |
|---|---|
| 电脑上的 **Wand 应用** | **不需要。** Impulse 会下载运行 Wand 修改器所需的少量文件。如果已安装 Wand 应用，Impulse 会直接读取它的文件且不做修改。在 Impulse 中使用 Wand 修改器时，请保持 Wand 应用关闭。 |
| **Wand 账号** | **用 Wand 修改器时需要。** 修改器来自 Wand 服务器，需要账号才能下载。 |
| Impulse 中 **设置 > 来源** 里的 **Wand 修改器** | **用 Wand 修改器时需要。** 这个开关不是 Wand 应用，而是修改器的来源。关掉它，所有 Wand 修改器都会从 Impulse 中消失。 |

如果你只用 Cheat Engine 修改表，完全不需要任何 Wand 相关内容，只要装好 Cheat Engine 就行。

</details>

<details>
<summary>哪些功能可以离线使用？</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine：** 装好 Cheat Engine 后，本地修改表可以离线使用。表里自带的脚本可能需要联网。
- **Wand：** 先联网运行一次修改器。只打开修改项列表并不会下载修改器。新版本可能需要重新下载。
- **地图：** 提前浏览你需要用到的区域和缩放级别。[标记的图片和视频](Maps.md#download-pin-media)需要单独下载。
- **帮助：** 按 **F1** 即可离线阅读 Wiki，图片需要联网加载。

出门前建议先断网测试一遍。游戏或启动器本身仍可能需要联网。

</details>

<details>
<summary>会拖慢我的游戏吗？</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

我们在 Windows 上测得空闲时大约占用 50-60 MB 内存。打开地图、视频和悬浮窗后会更高。如果帧率下降，可以[为该游戏关闭悬浮窗](Overlay.md#turn-off-the-overlay)，在同一场景下对比一下。

</details>

<details>
<summary>杀毒软件报毒了，Impulse 安全吗？</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

修改器会修改运行中游戏的内存，因此可能触发杀软提醒。但不要默认这就是误报。运行任何文件前，先看清被拦截的是哪个文件，并[验证你的下载](Troubleshooting.md#verify-your-download)。不要关闭杀毒软件。

</details>

## 游戏与修改器
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse 支持哪些游戏？</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

请查找匹配你的游戏、平台和版本的 [Wand 修改器](Games-and-trainers.md#pick-a-wand-trainer)或 Cheat Engine 修改表。我们不制作修改器，也不接受新增请求。你也可以[不开修改器直接使用悬浮窗和地图](Games-and-trainers.md#start-the-game-first)。

</details>

<details>
<summary>可以在联机游戏中使用吗？</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

请只在单人游戏中使用 Impulse。哪怕没开任何修改项，反作弊系统也可能拦截悬浮窗，甚至封禁账号。

</details>

<details>
<summary>什么是 .CT 文件？所有修改表都能用吗？</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Cheat Engine 修改表是一个包含游戏开关、数值和脚本的文件。Impulse 会通过 Cheat Engine 运行它。有些条目需要先开启其他条目、依赖受信任的 Lua 代码，或者暂不支持。[导入修改表](Cheat-Engine-tables.md)

</details>

<details>
<summary>可以同时运行 Wand 和 .CT 修改表吗？</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

可以。在 Impulse 里[先启动 Wand 修改器，再附加修改表](Cheat-Engine-tables.md#use-a-table-alongside-wand)。避免在两边同时修改同一个数值。

</details>

<details>
<summary>某个修改项失效了，谁能修复？</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

退出 Impulse，直接在 Wand 里试同一个修改器，或在 Cheat Engine 里试同一张修改表。如果那里也失效，请联系作者；如果只在 Impulse 里失效，请[附上日志提交问题](Troubleshooting.md#report-a-bug)。

</details>

## 地图与手机
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>我的游戏有交互式地图吗？</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

看看游戏页面上有没有地图预览。地图来自 Wand 和[插件](Plugins.md)等提供方。有修改器不代表一定有地图、实时位置或传送。如果没有现成地图，你也可以[自己建一张](Pins-in-the-game.md#which-way-fits-my-game)。

</details>

<details>
<summary>能把 Wand 里的地图进度导入过来吗？</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

可以。打开地图，选择 **⋯ > 从 Wand 导入**。这是[单向导入](Map-progress.md)，不是自动同步。

</details>

<details>
<summary>能帮忙修正过时的地图或标记吗？</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

原始地图由提供方维护。你可以[移动自己创建的标记副本](Maps.md#fix-a-misplaced-pin)，或导入其他玩家的修正包。如果原站上位置是对的，但在 Impulse 里错了，请[向我们报告](Troubleshooting.md#report-a-bug)。

</details>

<details>
<summary>能在 Android 或 iPhone 上看地图吗？</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

可以。在手机浏览器或 Android 应用中打开[手机面板](Remote-panel.md)，点击 **地图**。游戏和修改器依然运行在你的电脑上。

</details>

<details>
<summary>插件是什么？去哪里下载？</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

插件用于接入更多内容来源。[Impulse Maps Extended](Plugins.md) 可以添加来自 MapGenie 的地图。插件支持目前处于 alpha 阶段。

</details>

## 设置与支持
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>怎么查找设置或重播新手引导？</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

在主窗口按 **Ctrl+K**，即可搜索游戏、设置、操作和 Wiki 问题。按 **F1** 可以全文搜索 Wiki，或重播新手引导。[查看示例](Search-and-help.md)

</details>

<details>
<summary>Impulse 把我的数据存在哪里？</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windows 上在 `%LOCALAPPDATA%\Impulse`，Linux 上在 `~/.local/share/impulse/Local/Impulse`。打开 **设置 > 资源 > 数据文件夹**，点击 **打开** 就能直达。

里面存着你的设置、快捷键、修改表、地图进度和日志。删掉 `Impulse.exe` 不会删掉这些数据。要备份的话，先关闭 Impulse 再复制整个文件夹。换到另一台电脑后需要重新登录。

在 Windows 上，如果想连本地数据一起删除，使用 **设置 > 资源 > 卸载 Impulse**。

</details>

<details>
<summary>怎么关闭悬浮窗？</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

在 **设置 > 悬浮窗 > 模式** 中选择 **关**。如果只想[为某一款游戏关闭](Overlay.md#turn-off-the-overlay)，在该游戏页面选择 **⋯ > 悬浮窗模式**。

</details>

<details>
<summary>可以换主题吗？</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

可以。前往[设置 > 外观](Appearance.md)选择预设主题，或保存你自己的主题。

</details>

<details>
<summary>能加入我的语言吗？</summary>
<!-- en: can-you-add-my-language 43031a3a -->

我们暂时不新增内置语言。不过你可以以英语为蓝本，[在本地翻译界面](Localization.md)。

</details>

<details>
<summary>怎么支持这个项目？</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

可以[给仓库点星或赞赏](https://github.com/tweak-for-me/impulse#support)，在 [Discord](https://discord.gg/kVZX6EBWwx) 上帮别人解答问题，或者提交一份能稳定复现的[错误报告](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)。

</details>
