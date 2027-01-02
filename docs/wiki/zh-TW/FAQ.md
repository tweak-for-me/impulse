## 關於 Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse 是怎麼運作的？它是 Wand 的修補程式嗎？</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

不是。Impulse 是獨立的應用程式，不會修補或修改 Wand，也不必安裝 Wand 應用程式就能運作。

Impulse 本身不製作修改器，它負責執行別人製作的修改器，並提供修改項目清單、快捷鍵、重疊介面與地圖功能。修改器來自兩個彼此獨立的來源：

- **Wand 修改器**來自 Wand 線上目錄。Impulse 會登入您的 Wand 帳號，下載對應遊戲的修改器並執行。
- **CE 修改表**是您自行尋找並匯入的 `.CT` 檔案。Impulse 會透過電腦上安裝的 Cheat Engine 在背景執行它們。

無論使用哪一種，修改器都會載入至執行中的遊戲，直接修改記憶體中的數值（例如生命值或耐力）。關閉其中一個來源時，只會隱藏該來源的修改器，另一個仍可正常運作。

</details>

<details>
<summary>這合法嗎？會修改或破解遊戲檔案嗎？</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

Impulse 不做修補也不做破解，不會更動任何檔案，只是以您的個人帳號執行與官方用戶端相同的操作。此專案為獨立開發，與任何發行商皆無關聯。以上說明不構成法律建議。

</details>

<details>
<summary>可以在 Linux 上執行 Impulse 嗎？</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

可以，目前透過 Steam 與 Proton 提供實驗性支援。[Linux 指南](Linux.md)說明了如何搭配 Steam 啟動，以及如何附加至執行中的遊戲。

</details>

<details>
<summary>有使用時間限制或付費方案嗎？</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

沒有。Impulse 沒有任何時間限制或付費功能。各遊戲與修改器提供者則可能各有其使用規範。

</details>

<details>
<summary>我需要安裝 Wand 或註冊 Wand 帳號嗎？</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

您不需要安裝 Wand 應用程式；只有使用 Wand 修改器時才需要 Wand 帳號。

這裡提到的「Wand」可能指三種不同的東西：

| | 需要嗎？ |
|---|---|
| 電腦上的 **Wand 應用程式** | **不需要。** Impulse 會自行下載執行 Wand 修改器所需的少數檔案。如果已安裝 Wand，Impulse 會直接讀取其中的檔案且不會修改。在 Impulse 中使用 Wand 修改器時，請保持 Wand 應用程式關閉。 |
| **Wand 帳號** | **使用 Wand 修改器時需要。** 修改器來自需要登入帳號的 Wand 伺服器。 |
| **設定 > 來源** 中的 **Wand 修改器** | **使用 Wand 修改器時需要。** 這個開關不是指 Wand 應用程式，而是修改器的來源。關閉後，所有 Wand 修改器都會從 Impulse 中隱藏。 |

如果您只用 Cheat Engine 修改表，完全不需要任何 Wand 相關項目，只需要先安裝 Cheat Engine。

</details>

<details>
<summary>哪些功能可以離線使用？</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine：**只要已安裝 Cheat Engine，本機修改表即可離線運作。但修改表內建的腳本本身可能需要連網。
- **Wand：**請先在有網路時執行該修改器一次。只打開修改項目清單並不會下載修改器檔案，推出新版本後也可能需要重新下載。
- **地圖：**請先在有網路時瀏覽需要用到的區域與縮放層級。[標記圖片與影片](Maps.md#download-pin-media)須另外下載。
- **說明：**按下 **F1** 可離線閱讀百科，但圖片仍需連網載入。

出門前請先斷網測試一次。遊戲本身或啟動器仍可能需要網際網路連線。

</details>

<details>
<summary>會拖慢遊戲效能嗎？</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

我們在 Windows 實測待機時約佔用 50-60 MB 記憶體；開啟地圖、影片或重疊介面時會佔用更多。如果幀率下降，請先[關閉該遊戲的重疊介面](Overlay.md#turn-off-the-overlay)，並在同一個場景比較差異。

</details>

<details>
<summary>防毒軟體把 Impulse 標記為威脅，這安全嗎？</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

修改器會讀寫執行中遊戲的記憶體，因此很容易觸發警告。請勿直接當成誤判：先確認被標記的是哪個檔案，並在執行任何檔案前[驗證下載檔案](Troubleshooting.md#verify-your-download)。請保持防毒軟體開啟。

</details>

## 遊戲與修改器
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse 支援哪些遊戲？</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

請尋找符合您的遊戲、商店平台與版本的 [Wand 修改器](Games-and-trainers.md#pick-a-wand-trainer)或 Cheat Engine 修改表。我們不製作修改器，也不受理新增修改器的請求。即使沒有修改器，您也能[照常使用重疊介面與地圖](Games-and-trainers.md#start-the-game-first)。

</details>

<details>
<summary>可以在多人遊戲中使用嗎？</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

請僅於單人模式中使用 Impulse。就算沒有開啟任何修改項目，反作弊系統仍可能封鎖重疊介面，甚至封鎖您的帳號。

</details>

<details>
<summary>什麼是 .CT 檔案？每張修改表都能用嗎？</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Cheat Engine 修改表是包含遊戲控制項、數值與腳本的檔案，Impulse 會透過 Cheat Engine 執行它。部分項目必須先開啟其他項目才能使用，或需要信任 Lua 程式碼，也可能不在支援範圍內。[匯入修改表](Cheat-Engine-tables.md)

</details>

<details>
<summary>可以同時執行 Wand 與 .CT 修改表嗎？</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

可以。在 Impulse 中[先啟動 Wand 修改器，再附加修改表](Cheat-Engine-tables.md#use-a-table-alongside-wand)。請避免在兩邊同時修改相同的數值。

</details>

<details>
<summary>某個修改項目失效了，誰能修復？</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

請先關閉 Impulse，改在 Wand 中測試同一個修改器，或在 Cheat Engine 中測試同一張修改表。如果那邊也無效，請聯繫該修改器或修改表的作者；如果只在 Impulse 中失效，請[附上日誌回報問題](Troubleshooting.md#report-a-bug)。

</details>

## 地圖與手機
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>我的遊戲有互動式地圖嗎？</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

請查看遊戲頁面上是否有地圖預覽圖。地圖來自 Wand 與[擴充套件](Plugins.md)等來源。有修改器不代表一定有地圖、即時定位或傳送功能。如果沒有現成地圖，您可以[自行建立空白地圖](Pins-in-the-game.md#which-way-fits-my-game)。

</details>

<details>
<summary>能保留我在 Wand 上的地圖進度嗎？</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

可以。開啟地圖後選擇 **⋯ > 從 Wand 匯入**。這是[單向匯入](Map-progress.md)，並非自動同步。

</details>

<details>
<summary>你們能修正過時的地圖或標記嗎？</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

原始地圖由資料來源方維護。您可以[自行移動複本標記](Maps.md#fix-a-misplaced-pin)，或匯入其他玩家製作的修正地圖包。如果標記在原始來源的位置正確，只有在 Impulse 中偏移，請[回報問題](Troubleshooting.md#report-a-bug)。

</details>

<details>
<summary>可以在 Android 或 iPhone 上使用地圖嗎？</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

可以。在手機瀏覽器或 Android 應用程式中開啟[遠端面板](Remote-panel.md)，點選 **地圖** 即可。遊戲與您使用的修改器依然在電腦上執行。

</details>

<details>
<summary>什麼是擴充套件？要到哪裡取得？</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

擴充套件能為 Impulse 新增內容來源，例如 [Impulse Maps Extended](Plugins.md) 可加入來自 MapGenie 的地圖。擴充套件功能目前仍處於測試階段。

</details>

## 設定與支援
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>如何搜尋設定或重新播放教學導覽？</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

在主視窗按下 **Ctrl+K**，即可搜尋遊戲、設定、操作與百科問題。按下 **F1** 可進行全文搜尋或重播快速入門導覽。[查看範例](Search-and-help.md)

</details>

<details>
<summary>Impulse 把我的資料存在哪裡？</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windows 上位於 `%LOCALAPPDATA%\Impulse`，Linux 上則位於 `~/.local/share/impulse/Local/Impulse`。若想直接開啟資料夾，請前往 **設定 > 資源 > 資料目錄** 並點選 **開啟**。

裡面存放了您的設定、快捷鍵、修改表、地圖進度與日誌；刪除 `Impulse.exe` 不會一併刪除它們。要備份時，請先關閉 Impulse，再複製整個資料夾。換到另一台電腦使用時需要重新登入。

若想連同本機資料一併移除，請在 Windows 上使用 **設定 > 資源 > 解除安裝 Impulse**。

</details>

<details>
<summary>如何關閉重疊介面？</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

將 **設定 > 重疊介面 > 模式** 設為 **關**。若只想針對[單一遊戲](Overlay.md#turn-off-the-overlay)關閉，請在該遊戲頁面使用 **⋯ > 重疊介面模式**。

</details>

<details>
<summary>可以變更外觀主題嗎？</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

可以。前往[設定 > 外觀](Appearance.md)，選擇內建預設外觀或儲存您自己的風格。

</details>

<details>
<summary>能新增我的語言嗎？</summary>
<!-- en: can-you-add-my-language 43031a3a -->

目前暫不新增新的內建語言。您可以以英文為基準，[在本機自行翻譯介面](Localization.md)。

</details>

<details>
<summary>我要如何支持這個專案？</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

您可以[為這個儲存庫給顆星或贊助](https://github.com/tweak-for-me/impulse#support)、在 [Discord](https://discord.gg/kVZX6EBWwx) 協助其他使用者，或是提交我們能夠重現的 [Bug 回報](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)。

</details>
