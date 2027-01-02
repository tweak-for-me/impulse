## Impulse에 대해
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse는 어떻게 작동하나요? Wand 패치인가요?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

아닙니다. Impulse는 별도의 앱입니다. Wand를 패치하거나 수정하지 않으며 Wand 앱 없이도 작동합니다.

Impulse가 직접 트레이너를 만들지는 않습니다. 다른 사람이 만든 트레이너를 실행하고 모드 목록, 단축키, 오버레이, 맵 기능을 제공합니다. 트레이너는 서로 독립적인 두 가지 소스에서 가져옵니다.

- **Wand 트레이너**는 Wand의 온라인 카탈로그에서 가져옵니다. Impulse가 Wand 계정에 로그인해 게임에 맞는 트레이너를 다운로드하고 실행합니다.
- **CE 테이블**은 직접 찾아서 가져온 `.CT` 파일입니다. Impulse가 PC에 설치된 Cheat Engine으로 테이블을 실행합니다.

어느 쪽이든 실행 중인 게임에 트레이너를 불러와 메모리에서 체력이나 스태미나 같은 값을 바꿉니다. 한 소스를 끄면 해당 트레이너만 사라지고 다른 소스는 계속 작동합니다.

</details>

<details>
<summary>합법인가요? 파일을 패치하거나 크랙하나요?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

패치나 크랙은 전혀 하지 않습니다. Impulse는 파일을 변경하지 않으며 본인 계정으로 공식 클라이언트가 하는 작업을 수행할 뿐입니다. 독립 프로젝트이며 어떤 퍼블리셔와도 관련이 없습니다. 이 답변은 법률 자문이 아닙니다.

</details>

<details>
<summary>Linux에서도 Impulse를 실행할 수 있나요?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

네, Steam과 Proton을 통해 실험적으로 지원합니다. [Linux 가이드](Linux.md)에서 Steam 실행 방법과 이미 실행 중인 게임에 연결하는 방법을 확인하세요.

</details>

<details>
<summary>시간 제한이나 유료 요금제가 있나요?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

아니요. Impulse에는 시간 제한이나 유료 기능이 없습니다. 게임과 트레이너 제공업체에는 각자의 조건이 있을 수 있습니다.

</details>

<details>
<summary>Wand 앱이나 Wand 계정이 필요한가요?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

Wand 앱은 필요하지 않습니다. Wand 계정은 필요하지만, Wand 트레이너를 쓸 때만 해당합니다.

여기서 "Wand"는 서로 다른 세 가지를 가리킵니다.

| | 필요한가요? |
|---|---|
| PC에 설치된 **Wand 앱** | **아니요.** Impulse가 Wand 트레이너 실행에 필요한 몇 가지 파일을 직접 다운로드합니다. 앱이 설치되어 있다면 해당 파일을 그대로 쓰며 수정하지 않습니다. Impulse에서 Wand 트레이너를 쓰는 동안에는 Wand 앱을 닫아 두세요. |
| **Wand 계정** | **네, Wand 트레이너를 쓸 때 필요합니다.** 트레이너가 Wand 서버에서 제공되며, 서버에서 계정을 요구합니다. |
| Impulse의 **설정 > 소스**에 있는 **Wand 트레이너** | **네, Wand 트레이너를 쓸 때 필요합니다.** 이 스위치는 Wand 앱이 아니라 트레이너 소스를 켜고 끄는 옵션입니다. 끄면 모든 Wand 트레이너가 Impulse에서 사라집니다. |

Cheat Engine 테이블만 사용한다면 Wand 관련 항목은 전혀 필요 없습니다. 대신 Cheat Engine은 설치되어 있어야 합니다.

</details>

<details>
<summary>오프라인에서는 무엇이 작동하나요?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** Cheat Engine이 설치되어 있으면 로컬 테이블이 작동합니다. 테이블 내부 스크립트가 인터넷을 요구할 수는 있습니다.
- **Wand:** 온라인 상태에서 트레이너를 한 번 실행해 두세요. 모드 목록만 열어서는 트레이너가 다운로드되지 않습니다. 새 버전은 다시 다운로드해야 할 수 있습니다.
- **맵:** 필요한 지역과 확대 단계를 미리 열어 두세요. [핀 사진과 동영상](Maps.md#download-pin-media)은 따로 다운로드합니다.
- **도움말:** **F1**을 누르면 오프라인에서도 위키를 읽을 수 있습니다. 이미지는 인터넷 연결이 필요합니다.

외출 전에 연결을 끊고 미리 테스트해 보세요. 게임이나 런처 자체가 인터넷을 요구할 수도 있습니다.

</details>

<details>
<summary>게임이 느려지지 않나요?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

Windows 유휴 상태에서 메모리를 약 50-60MB 사용하는 것으로 측정되었습니다. 맵, 동영상, 오버레이를 사용하면 더 늘어날 수 있습니다. 프레임이 떨어진다면 [해당 게임에서 오버레이를 끄고](Overlay.md#turn-off-the-overlay) 같은 장면에서 비교해 보세요.

</details>

<details>
<summary>백신 프로그램이 Impulse를 감지했어요. 안전한가요?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

트레이너는 실행 중인 게임의 메모리를 수정하므로 백신 경고가 뜰 수 있습니다. 하지만 무조건 오탐으로 여기지 마세요. 어떤 파일이 감지되었는지 확인하고 실행 전에 [다운로드를 검증](Troubleshooting.md#verify-your-download)하세요. 백신은 끄지 마세요.

</details>

## 게임 및 트레이너
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse는 어떤 게임을 지원하나요?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

게임, 스토어, 버전에 맞는 [Wand 트레이너](Games-and-trainers.md#pick-a-wand-trainer)나 Cheat Engine 테이블을 찾아보세요. Impulse는 트레이너를 직접 만들거나 제작 요청을 받지 않습니다. [트레이너 없이 오버레이와 맵만 사용할 수도 있습니다](Games-and-trainers.md#start-the-game-first).

</details>

<details>
<summary>멀티플레이어에서 사용해도 되나요?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Impulse는 싱글플레이어에서만 사용하세요. 모드를 켜지 않더라도 안티치트 시스템이 오버레이를 차단하거나 계정을 정지할 수 있습니다.

</details>

<details>
<summary>.CT 파일이 무엇인가요? 모든 테이블이 작동하나요?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Cheat Engine 테이블은 게임용 조작 항목, 값, 스크립트를 담은 파일입니다. Impulse가 Cheat Engine으로 이를 실행합니다. 일부 항목은 다른 항목을 먼저 켜야 작동하거나, Lua 코드 신뢰 승인이 필요하거나, 지원되지 않을 수 있습니다. [테이블 가져오기](Cheat-Engine-tables.md)

</details>

<details>
<summary>Wand와 .CT 파일을 함께 실행할 수 있나요?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

네. Impulse에서 [Wand 트레이너를 먼저 실행한 뒤 테이블을 연결하세요](Cheat-Engine-tables.md#use-a-table-alongside-wand). 양쪽에서 같은 값을 동시에 바꾸지 않는 것이 좋습니다.

</details>

<details>
<summary>모드가 작동하지 않아요. 누가 고칠 수 있나요?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

Impulse 없이 Wand에서 같은 트레이너를, 또는 Cheat Engine에서 같은 테이블을 테스트해 보세요. 거기서도 안 되면 제작자에게 문의하세요. Impulse에서만 안 된다면 [로그와 함께 제보해 주세요](Troubleshooting.md#report-a-bug).

</details>

## 맵 및 휴대폰
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>내 게임에도 인터랙티브 맵이 있나요?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

게임 페이지에 맵 미리보기가 있는지 확인하세요. 맵은 Wand나 [플러그인](Plugins.md) 같은 제공업체에서 가져옵니다. 트레이너가 있다고 해서 맵, 실시간 위치 표시, 텔레포트가 반드시 제공되는 것은 아닙니다. 맵이 없다면 [직접 만들 수 있습니다](Pins-in-the-game.md#which-way-fits-my-game).

</details>

<details>
<summary>Wand의 맵 진행 상황을 가져올 수 있나요?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

네. 맵을 열고 **⋯ > Wand에서 가져오기**를 선택하세요. 자동 동기화가 아니라 [단방향 가져오기](Map-progress.md)입니다.

</details>

<details>
<summary>오래된 맵이나 핀을 수정해 줄 수 있나요?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

원본은 제공업체가 관리합니다. 대신 [내 사본 핀을 만들어 직접 옮기거나](Maps.md#fix-a-misplaced-pin) 다른 플레이어가 수정한 팩을 가져올 수 있습니다. 원본에서는 위치가 맞는데 Impulse에서만 틀리게 보인다면 [제보해 주세요](Troubleshooting.md#report-a-bug).

</details>

<details>
<summary>Android나 iPhone에서 맵을 쓸 수 있나요?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

네. 모바일 브라우저나 Android 앱에서 [원격 패널](Remote-panel.md)을 열고 **맵**을 탭하세요. 게임과 트레이너는 계속 PC에서 실행됩니다.

</details>

<details>
<summary>플러그인이 무엇이며 어디서 구하나요?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

플러그인은 콘텐츠 소스를 추가해 줍니다. [Impulse Maps Extended](Plugins.md)는 MapGenie 맵을 추가합니다. 플러그인 지원은 현재 알파 단계입니다.

</details>

## 설정 및 지원
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>설정을 찾거나 튜토리얼을 다시 보려면 어떻게 하나요?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

메인 창에서 **Ctrl+K**를 누르면 게임, 설정, 작업, 위키 질문을 찾을 수 있습니다. **F1**을 누르면 전체 내용을 검색하거나 둘러보기를 다시 볼 수 있습니다. [예시 보기](Search-and-help.md)

</details>

<details>
<summary>Impulse는 데이터를 어디에 저장하나요?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windows는 `%LOCALAPPDATA%\Impulse`, Linux는 `~/.local/share/impulse/Local/Impulse`에 저장합니다. 폴더를 열려면 **설정 > 리소스 > 데이터 폴더**에서 **열기**를 클릭하세요.

여기에는 설정, 단축키, 테이블, 맵 진행 상황, 로그가 들어 있습니다. `Impulse.exe`를 지워도 이 데이터는 사라지지 않습니다. 백업하려면 Impulse를 닫고 이 폴더를 복사하세요. 다른 PC에서는 다시 로그인해야 합니다.

Windows에서 로컬 데이터까지 삭제하려면 **설정 > 리소스 > Impulse 제거**를 사용하세요.

</details>

<details>
<summary>오버레이는 어떻게 끄나요?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

**설정 > 오버레이 > 모드**를 **꺼짐**으로 설정하세요. [특정 게임만 바꾸려면](Overlay.md#turn-off-the-overlay) 해당 게임 페이지의 **⋯ > 오버레이 모드**를 사용하세요.

</details>

<details>
<summary>테마를 바꿀 수 있나요?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

네. [설정 > 모양](Appearance.md)에서 프리셋을 선택하거나 직접 만들어 저장할 수 있습니다.

</details>

<details>
<summary>내 언어를 추가해 줄 수 있나요?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

현재는 새 언어를 추가하지 않고 있습니다. 대신 영어를 바탕으로 [로컬에서 인터페이스를 번역](Localization.md)할 수 있습니다.

</details>

<details>
<summary>프로젝트는 어떻게 후원할 수 있나요?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[저장소에 별표를 누르거나 후원하거나](https://github.com/tweak-for-me/impulse#support), [Discord](https://discord.gg/kVZX6EBWwx)에서 다른 사용자를 도와주거나, 재현 가능한 [버그 제보](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)를 보내 주세요.

</details>
