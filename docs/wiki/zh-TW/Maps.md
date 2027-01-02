## 追蹤收集品
<!-- en: track-collectibles 0695380a -->

點選遊戲頁面上的地圖預覽圖。以 Death Stranding 2 為例，開啟 **Australia**，搜尋 `hot spring`，再選擇 **地點**。勾選您去過的第一個地點後，**已找到** 就會顯示 **1 / 11**。

![從遊戲頁面開啟 Australia 地圖](images/map-preview.webp)
![搜尋 hot spring 並選擇「地點」，其中一個結果已標記為已找到](images/found.webp)

[從 Wand 匯入已找到紀錄、儲存篩選或重設進度](Map-progress.md)

## 在地圖上找到自己
<!-- en: find-yourself-on-the-map 0a871877 -->

遊玩時點一下地圖並按下 **F**，就能追蹤您的位置。開啟任一標記後選擇 **追蹤**，即可鎖定該目標。[查看遊戲內標記](Pins-in-the-game.md)

<details>
<summary>玩家標記不見了或不容易看見</summary>
<!-- en: my-marker-is-missing-or-hard-to-see b64edd3f -->

如果找不到 **追蹤玩家**，請[查看如何設定地圖](Pins-in-the-game.md#which-way-fits-my-game)。如果標記不明顯，請開啟 **圖層 > 玩家**，改用 **大**、**箭頭**，並換成對比鮮明的顏色。

![「圖層」選單中的玩家顏色、大小與形狀設定](images/map-player.webp)

</details>

<details>
<summary>傳送至標記或空白處</summary>
<!-- en: teleport-to-a-pin-or-an-empty-spot 77822b9f -->

若修改器支援傳送，開啟標記後點選 **傳送** 並確認即可。若想前往未標記的地點，在地圖上按右鍵並選擇 **傳送到這裡**（此功能需要修改器提供玩家高度資料）。

落地高度偏低嗎？若選單中有 **⋯ > 傳送高度**，可以試著加上一點正數偏移量。此設定以遊戲單位計算，會套用到之後的傳送操作；設回 `0` 即可復原。

![地圖選單中的傳送高度設定](images/map-height.webp)

</details>

## 修正偏移的標記
<!-- en: fix-a-misplaced-pin b4a5ee53 outdated -->

在 **地點** 中對內建標記按右鍵，選擇 **建立我的複本**。Impulse 會隱藏原始標記；按住 **Alt** 並拖曳複本，即可移到正確位置。

![地點右鍵選單中的「建立我的複本」](images/move-pin.webp)

少了一個標記嗎？在地圖上按右鍵並選擇 **在此新增我的標記**。若想分享您的修改，請使用 **⋯ > 匯出地圖包**；其他玩家則可使用 **匯入地圖包**。

## 下載標記媒體
<!-- en: download-pin-media 1e3ea7c9 -->

在電腦上開啟右下角的 **⋯**，選擇 **下載標記媒體**。

![地圖選單中的「下載標記媒體」](images/pin-media.webp)

選擇區域或 **整張地圖**，勾選 **預覽圖與原圖**、**影片** 或兩者皆選。點選 **下載** 並保持地圖開啟；即使中途關閉，之後也能繼續下載。

![區域、圖片與影片選項、可用空間與下載按鈕](images/download.webp)

這個功能只會保存標記的圖片與影片，不會下載地圖底圖。離線遊玩前，請先瀏覽您會用到的區域與縮放層級，再斷網測試看看。若空間不足，請檢查 **設定 > 資源 > 媒體快取上限**。

如果在 Windows 上播放影片時需要 AV1 解碼器，請在播放器中點選 **取得 AV1 Video Extension**。

[更多地圖來源](Plugins.md) · [在手機上使用地圖](Remote-panel.md#open-a-map) · [同步地圖進度](Cloud-sync.md)
