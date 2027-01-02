## Impulseについて
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulseの仕組みは？Wandのパッチですか？</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

いいえ。Impulseは独立したアプリです。Wandにパッチを当てたり改変したりせず、Wandアプリなしでも動作します。

Impulse自体はトレーナーを作りません。他の作成者によるトレーナーを実行し、チート項目の一覧、ホットキー、オーバーレイ、マップを提供するアプリです。トレーナーの取得元は、互いに独立した次の2種類です。

- **Wandトレーナー** はWandのオンラインカタログから取得します。ImpulseがあなたのWandアカウントにログインし、対象ゲームのトレーナーをダウンロードして実行します。
- **CEテーブル** は、自分で探してインポートする `.CT` ファイルです。PCにインストールされたCheat Engine経由で実行します。

どちらの場合も、実行中のゲームにトレーナーを読み込み、メモリ上の体力やスタミナなどを書き換えます。片方のソースをOFFにしても消えるのはそちらだけで、もう片方はそのまま使えます。

</details>

<details>
<summary>合法ですか？パッチやクラックはしていますか？</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

パッチやクラックは一切行いません。Impulseはファイルを改変せず、あなたのアカウントに対して公式クライアントと同じことを行います。独立したプロジェクトであり、いかなるパブリッシャーとも提携していません。なお、これは法的助言ではありません。

</details>

<details>
<summary>Linuxでも動かせますか？</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

はい、実験的ですがSteamとProton経由で動作します。Steamでの起動や実行中ゲームへのアタッチ手順は[Linuxガイド](Linux.md)をご覧ください。

</details>

<details>
<summary>時間制限や有料プランはありますか？</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

いいえ。Impulseに時間制限や有料機能はありません。ゲームやトレーナー提供元の条件はそれぞれ別に適用されます。

</details>

<details>
<summary>WandアプリやWandアカウントは必要ですか？</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Wandアプリは不要です。Wandアカウントは必要ですが、Wandトレーナーを使う場合のみです。

ここでいう「Wand」は次の3つを指します。

| | 必要？ |
|---|---|
| PC上の **Wandアプリ** | **いいえ。** トレーナーの実行に必要な少数のファイルはImpulseがダウンロードします。Wandアプリがインストール済みなら、そのファイルを改変せずに参照します。ImpulseでWandトレーナーを使う間はWandアプリを閉じてください。 |
| **Wandアカウント** | **はい（Wandトレーナーのみ）。** Wandサーバーから取得するため、アカウントが必要です。 |
| Impulse内の **設定 > ソース** にある **Wandトレーナー** | **はい（Wandトレーナーのみ）。** これはWandアプリではなくトレーナーの取得元のスイッチです。OFFにするとImpulse上からすべて非表示になります。 |

Cheat Engineテーブルだけを使うなら、Wand関連は何も要りません。代わりにCheat Engineのインストールが必要です。

</details>

<details>
<summary>オフラインで使えるものは？</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine：** Cheat Engineが入っていればローカルのテーブルが使えます。ただしテーブル内のスクリプトが通信を必要とする場合があります。
- **Wand：** オンライン状態で一度トレーナーを実行しておいてください。チート項目一覧を開くだけではダウンロードされません。新しいバージョンは再ダウンロードが必要なことがあります。
- **マップ：** 必要なエリアとズーム倍率を事前に表示しておいてください。[ピンの画像や動画](Maps.md#download-pin-media)は別でダウンロードします。
- **ヘルプ：** オフラインでも **F1** でWikiを読めます。画像の表示には通信が必要です。

外出前にネットを切った状態で動作を確認してください。ゲームやランチャー側が接続を必要とする場合もあります。

</details>

<details>
<summary>ゲームは重くなりますか？</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Windowsでの待機時メモリ使用量は約50〜60 MB（実測）です。マップ、動画、オーバーレイを使うと増えます。フレームレートが下がる場合は、[そのゲームのオーバーレイをOFFにして](Overlay.md#turn-off-the-overlay)同じシーンで比べてみてください。

</details>

<details>
<summary>セキュリティソフトに検出されました。安全ですか？</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

トレーナーは実行中のゲームのメモリを書き換えるため、警告が出ることがあります。ただし誤検知と決めつけないでください。検出されたファイル名を確認し、実行前に[ダウンロードを検証](Troubleshooting.md#verify-your-download)してください。セキュリティソフトは有効のままにしておいてください。

</details>

## ゲームとトレーナー
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>どのゲームに対応していますか？</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

ゲームのタイトル・ストア・バージョンに合う[Wandトレーナー](Games-and-trainers.md#pick-a-wand-trainer)かCheat Engineテーブルを探してください。トレーナーの新規作成やリクエストは受け付けていません。トレーナーなしでも[オーバーレイやマップは使えます](Games-and-trainers.md#start-the-game-first)。

</details>

<details>
<summary>マルチプレイヤーでも使えますか？</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Impulseはシングルプレイヤー専用です。チート項目を使っていなくても、アンチチートにオーバーレイをブロックされたりアカウントをBANされたりする恐れがあります。

</details>

<details>
<summary>.CTファイルとは？どのテーブルも動きますか？</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

ゲーム向けの操作項目・値・スクリプトをまとめたCheat Engine用ファイルです。ImpulseはCheat Engineを使って読み込みます。別の項目を先にONにする必要があるものや、信頼済みLuaコードが要るもの、非対応のものもあります。[テーブルをインポートする](Cheat-Engine-tables.md)

</details>

<details>
<summary>Wandと.CTを同時に動かせますか？</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

はい。Impulseで[先にWandトレーナーを起動してからテーブルをアタッチ](Cheat-Engine-tables.md#use-a-table-alongside-wand)してください。同じ値を両方で書き換えないよう注意してください。

</details>

<details>
<summary>チート項目が動かなくなりました。誰に相談すればいいですか？</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Impulseを使わずに、同じトレーナーをWandで、または同じテーブルをCheat Engineで試してください。そちらでも動かない場合は作成者へ連絡してください。Impulseでのみ動かない場合は、[ログを添えて報告](Troubleshooting.md#report-a-bug)してください。

</details>

## マップとスマートフォン
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>自分のゲームにインタラクティブマップはありますか？</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

ゲームページにマッププレビューがあるか確認してください。マップはWandや[プラグイン](Plugins.md)などの提供元から取得します。トレーナーがあっても、マップ・現在地表示・テレポートがあるとは限りません。マップがない場合は[自分で作成](Pins-in-the-game.md#which-way-fits-my-game)できます。

</details>

<details>
<summary>Wandのマップ進捗を引き継げますか？</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

はい。マップを開いて **⋯ > Wand からインポート** を選びます。自動同期ではなく[一方向のインポート](Map-progress.md)です。

</details>

<details>
<summary>古いマップやピンを修正してもらえますか？</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

元のデータは各提供元が管理しています。[ピンのコピーを自分で移動](Maps.md#fix-a-misplaced-pin)するか、他のプレイヤーが作った修正を取り込んでください。提供元では正しいのにImpulseでずれている場合は、[報告](Troubleshooting.md#report-a-bug)してください。

</details>

<details>
<summary>AndroidやiPhoneでもマップを使えますか？</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

はい。モバイルブラウザまたはAndroidアプリで[リモート操作パネル](Remote-panel.md)を開き、**マップ** をタップします。ゲームとトレーナーはPC側で動き続けます。

</details>

<details>
<summary>プラグインとは？どこで入手できますか？</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

コンテンツの取得元を追加する仕組みです。[Impulse Maps Extended](Plugins.md)を使うとMapGenieのマップを追加できます。プラグイン対応はアルファ版です。

</details>

## 設定とサポート
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>設定の探し方やチュートリアルの再表示方法は？</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

メインウィンドウで **Ctrl+K** を押すと、ゲーム・設定・操作・Wikiの質問を検索できます。**F1** を押すと全文検索やガイドツアーの再表示ができます。[例を見る](Search-and-help.md)

</details>

<details>
<summary>データはどこに保存されていますか？</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windowsでは `%LOCALAPPDATA%\Impulse`、Linuxでは `~/.local/share/impulse/Local/Impulse` です。**設定 > リソース > データフォルダ** の **開く** からフォルダを開けます。

設定、ホットキー、テーブル、マップの進捗、ログが入っています。`Impulse.exe` を削除してもこれらは消えません。バックアップするときはImpulseを終了してフォルダごとコピーしてください。別のPCでは再ログインが必要です。

Windowsでローカルデータごと削除するには、**設定 > リソース > Impulseをアンインストール** を使ってください。

</details>

<details>
<summary>オーバーレイをOFFにする方法は？</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

**設定 > オーバーレイ > モード** を **OFF** にします。[特定のゲームだけ](Overlay.md#turn-off-the-overlay)変えたい場合は、ゲームページの **⋯ > オーバーレイモード** を使ってください。

</details>

<details>
<summary>テーマを変更できますか？</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

はい。[設定 > 外観](Appearance.md)からプリセットを選ぶか、自分好みに保存できます。

</details>

<details>
<summary>新しい言語を追加してもらえますか？</summary>
<!-- en: can-you-add-my-language 43031a3a -->

現在は新しい言語の追加を行っていません。英語を元に[手元でUIを翻訳](Localization.md)することはできます。

</details>

<details>
<summary>プロジェクトを支援する方法は？</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[リポジトリにスターを付けるか寄付する](https://github.com/tweak-for-me/impulse#support)、[Discord](https://discord.gg/kVZX6EBWwx)で他の人を助ける、再現手順付きの[バグ報告](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)を送ることで支援できます。

</details>
