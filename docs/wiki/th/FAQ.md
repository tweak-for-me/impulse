## เกี่ยวกับ Impulse
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse ทำงานอย่างไร? เป็นแพตช์ของ Wand หรือไม่?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

ไม่ใช่ Impulse เป็นแอปแยกต่างหาก ไม่ได้แพตช์หรือแก้ไข Wand และใช้งานได้โดยไม่ต้องมีแอป Wand

Impulse ไม่ได้สร้างเทรนเนอร์เอง แต่รันเทรนเนอร์ที่คนอื่นสร้างแล้วเพิ่มรายการม็อด ปุ่มลัด โอเวอร์เลย์ และแผนที่ให้ เทรนเนอร์มาจากสองแหล่งที่แยกจากกัน:

- **เทรนเนอร์ Wand** มาจากแคตตาล็อกออนไลน์ของ Wand โดย Impulse จะลงชื่อเข้าใช้บัญชี Wand ของคุณ ดาวน์โหลดเทรนเนอร์สำหรับเกม แล้วรันให้
- **ตาราง CE** คือไฟล์ `.CT` ที่คุณหาและนำเข้าเอง Impulse จะรันผ่าน Cheat Engine ที่ติดตั้งอยู่ในเครื่องของคุณ

ไม่ว่าแบบไหน เทรนเนอร์จะโหลดเข้าเกมที่กำลังรันแล้วแก้ค่าอย่างพลังชีวิตหรือความอึดในหน่วยความจำ หากปิดแหล่งที่มาหนึ่ง เฉพาะเทรนเนอร์จากแหล่งนั้นจะหายไป อีกแหล่งยังใช้งานได้ตามปกติ

</details>

<details>
<summary>ถูกกฎหมายหรือไม่? มีการแพตช์หรือแคร็กอะไรไหม?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

ไม่มีการแพตช์และไม่มีการแคร็ก Impulse ไม่แก้ไขไฟล์ใดๆ และทำในสิ่งที่ไคลเอนต์ทางการทำสำหรับบัญชีของคุณเอง โปรเจกต์นี้เป็นอิสระและไม่เกี่ยวข้องกับผู้จัดจำหน่ายเกมรายใด ทั้งนี้ไม่ใช่คำแนะนำทางกฎหมาย

</details>

<details>
<summary>รัน Impulse บน Linux ได้ไหม?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

ได้ แบบทดลอง ผ่าน Steam และ Proton [คู่มือ Linux](Linux.md)อธิบายวิธีเริ่มผ่าน Steam และการเชื่อมเข้าเกมที่กำลังรันอยู่

</details>

<details>
<summary>มีจำกัดเวลาหรือต้องจ่ายเงินไหม?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

ไม่มี Impulse ไม่มีข้อจำกัดเวลาและไม่มีฟีเจอร์ที่ต้องจ่ายเงิน ส่วนเกมและผู้ให้บริการเทรนเนอร์แต่ละเจ้าอาจมีเงื่อนไขของตัวเอง

</details>

<details>
<summary>ต้องมีแอป Wand หรือบัญชี Wand ไหม?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

ไม่ต้องมีแอป Wand แต่ต้องมีบัญชี Wand เฉพาะตอนใช้เทรนเนอร์ Wand เท่านั้น

คำว่า “Wand” ในที่นี้อาจหมายถึงสามอย่างที่ต่างกัน:

| | จำเป็นไหม? |
|---|---|
| **แอป Wand** บนพีซี | **ไม่ต้อง** Impulse จะดาวน์โหลดไฟล์ไม่กี่ไฟล์ที่ใช้รันเทรนเนอร์ Wand หากมีแอปติดตั้งอยู่ Impulse จะใช้ไฟล์จากแอปโดยไม่แก้ไขอะไร ปิดแอปไว้ระหว่างใช้เทรนเนอร์ Wand ใน Impulse |
| **บัญชี Wand** | **ต้องมี สำหรับเทรนเนอร์ Wand** เพราะโหลดมาจากเซิร์ฟเวอร์ของ Wand ซึ่งต้องลงชื่อเข้าใช้ |
| **เทรนเนอร์ Wand** ใน Impulse ที่ **ตั้งค่า > แหล่งที่มา** | **ต้องเปิด สำหรับเทรนเนอร์ Wand** สวิตช์นี้ไม่ใช่แอป Wand แต่เป็นแหล่งที่มาของเทรนเนอร์ หากปิดไว้เทรนเนอร์ Wand ทั้งหมดจะหายจาก Impulse |

หากใช้เฉพาะตาราง Cheat Engine คุณไม่ต้องมีอะไรจาก Wand เลย แค่ต้องติดตั้ง Cheat Engine ไว้

</details>

<details>
<summary>อะไรบ้างที่ใช้งานแบบออฟไลน์ได้?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** ตารางในเครื่องใช้งานได้เมื่อติดตั้ง Cheat Engine ไว้ แต่สคริปต์ในตัวตารางเองอาจต้องใช้อินเทอร์เน็ต
- **Wand:** เปิดเทรนเนอร์ตอนต่อเน็ตอย่างน้อยหนึ่งครั้ง การเปิดดูรายการม็อดเฉยๆ ยังไม่ดาวน์โหลดเทรนเนอร์ เวอร์ชันใหม่อาจต้องดาวน์โหลดเพิ่ม
- **แผนที่:** ลองเปิดพื้นที่และระดับซูมที่ต้องการไว้ล่วงหน้า [ดาวน์โหลดภาพและวิดีโอของหมุด](Maps.md#download-pin-media)แยกต่างหาก
- **วิธีใช้:** กด **F1** เพื่ออ่านวิกิแบบออฟไลน์ได้ แต่รูปภาพต้องต่อเน็ต

ทดสอบแบบไม่ต่อเน็ตก่อนเดินทางเสมอ ตัวเกมหรือลันเชอร์เองอาจยังต้องใช้อินเทอร์เน็ตอยู่

</details>

<details>
<summary>จะทำให้เกมช้าลงไหม?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

เราทดสอบบน Windows พบว่าตอนไม่ได้ทำอะไรใช้ RAM ประมาณ 50-60 MB แต่แผนที่ วิดีโอ และโอเวอร์เลย์อาจใช้มากขึ้น หากเฟรมเรตตก ลอง[ปิดโอเวอร์เลย์สำหรับเกมนั้น](Overlay.md#turn-off-the-overlay)แล้วเปรียบเทียบในฉากเดียวกัน

</details>

<details>
<summary>แอนติไวรัสแจ้งเตือน Impulse ปลอดภัยไหม?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

เทรนเนอร์แก้ไขหน่วยความจำของเกมที่กำลังรัน จึงอาจทำให้เกิดการแจ้งเตือนได้ อย่าเพิ่งสรุปว่าเป็นการแจ้งเตือนผิดพลาด ให้ตรวจดูว่าไฟล์ไหนถูกแจ้งเตือนและ[ตรวจสอบไฟล์ที่ดาวน์โหลด](Troubleshooting.md#verify-your-download)ก่อนสั่งรัน และเปิดแอนติไวรัสไว้ตามปกติ

</details>

## เกมและเทรนเนอร์
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse รองรับเกมอะไรบ้าง?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

มองหา[เทรนเนอร์ Wand](Games-and-trainers.md#pick-a-wand-trainer)หรือตาราง Cheat Engine ที่ตรงกับเกม ร้านค้า และเวอร์ชันของคุณ เราไม่ได้สร้างเทรนเนอร์เองและไม่รับคำขอทำเทรนเนอร์ใหม่ แต่คุณยัง[ใช้โอเวอร์เลย์และแผนที่โดยไม่มีเทรนเนอร์ได้](Games-and-trainers.md#start-the-game-first)

</details>

<details>
<summary>ใช้ในโหมดผู้เล่นหลายคนได้ไหม?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

ใช้ Impulse เฉพาะโหมดเล่นคนเดียวเท่านั้น แม้ไม่เปิดม็อด ระบบกันโกงก็อาจบล็อกโอเวอร์เลย์หรือแบนบัญชีคุณได้

</details>

<details>
<summary>ไฟล์ .CT คืออะไร? ใช้ได้ทุกตารางไหม?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

ตาราง Cheat Engine คือไฟล์ที่รวมตัวควบคุม ค่าต่างๆ และสคริปต์สำหรับเกม Impulse ใช้ Cheat Engine เพื่อรันตารางนั้น บางรายการต้องเปิดอีกรายการก่อน ต้องใช้โค้ด Lua ที่เชื่อถือได้ หรือยังไม่รองรับ [นำเข้าตาราง](Cheat-Engine-tables.md)

</details>

<details>
<summary>รัน Wand กับไฟล์ .CT พร้อมกันได้ไหม?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

ได้ ใน Impulse ให้[เริ่มเทรนเนอร์ Wand ก่อน แล้วค่อยเชื่อมตาราง](Cheat-Engine-tables.md#use-a-table-alongside-wand) หลีกเลี่ยงการแก้ค่าเดียวกันทั้งสองที่

</details>

<details>
<summary>ม็อดหยุดทำงาน ใครแก้ให้ได้?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

ลองเปิดเทรนเนอร์เดิมใน Wand หรือตารางเดิมใน Cheat Engine โดยไม่ผ่าน Impulse หากพังเหมือนกัน ให้ติดต่อผู้สร้างเทรนเนอร์หรือตารางนั้น แต่หากพังเฉพาะใน Impulse ให้[รายงานพร้อมไฟล์บันทึก](Troubleshooting.md#report-a-bug)

</details>

## แผนที่และโทรศัพท์
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>เกมของฉันมีแผนที่แบบโต้ตอบได้ไหม?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

ดูว่ามีภาพตัวอย่างแผนที่บนหน้าเกมหรือไม่ แผนที่มาจากผู้ให้บริการหลายแหล่ง รวมถึง Wand และ[ปลั๊กอิน](Plugins.md) การมีเทรนเนอร์ไม่ได้รับประกันว่าจะมีแผนที่ ตำแหน่งสด หรือการเทเลพอร์ต หากไม่มีแผนที่ คุณสามารถ[สร้างแผนที่เองได้](Pins-in-the-game.md#which-way-fits-my-game)

</details>

<details>
<summary>เก็บความคืบหน้าแผนที่จาก Wand ต่อได้ไหม?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

ได้ เปิดแผนที่แล้วเลือก **⋯ > นำเข้าจาก Wand** เป็นการ[นำเข้าทางเดียว](Map-progress.md) ไม่ใช่การซิงค์อัตโนมัติ

</details>

<details>
<summary>ช่วยแก้แผนที่หรือหมุดที่ล้าสมัยได้ไหม?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

ผู้ให้บริการเป็นคนดูแลข้อมูลต้นฉบับ แต่คุณ[ย้ายหมุดสำเนาของคุณเองได้](Maps.md#fix-a-misplaced-pin) หรือนำเข้าจุดที่ผู้เล่นคนอื่นแก้ไว้แล้ว หากจุดนั้นถูกต้องที่ต้นทางแต่ผิดใน Impulse โปรด[รายงานให้เราทราบ](Troubleshooting.md#report-a-bug)

</details>

<details>
<summary>ใช้แผนที่บน Android หรือ iPhone ได้ไหม?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

ได้ เปิด[แผงรีโมต](Remote-panel.md)บนเบราว์เซอร์มือถือหรือแอป Android แล้วแตะ **แผนที่** โดยเกมและเทรนเนอร์ยังคงรันอยู่บนพีซีของคุณ

</details>

<details>
<summary>ปลั๊กอินคืออะไร? หาได้จากที่ไหน?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

ปลั๊กอินช่วยเพิ่มแหล่งเนื้อหา [Impulse Maps Extended](Plugins.md) เพิ่มแผนที่จาก MapGenie การรองรับปลั๊กอินยังอยู่ในช่วงอัลฟา

</details>

## การตั้งค่าและการสนับสนุน
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>หาการตั้งค่าหรือเล่นทัวร์แนะนำซ้ำได้อย่างไร?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

กด **Ctrl+K** ในหน้าต่างหลักเพื่อค้นหาเกม การตั้งค่า คำสั่ง และคำถามในวิกิ กด **F1** เพื่อค้นหาข้อความทั้งหมดหรือเล่นทัวร์แนะนำซ้ำ [ดูตัวอย่าง](Search-and-help.md)

</details>

<details>
<summary>Impulse เก็บข้อมูลไว้ที่ไหน?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

อยู่ที่ `%LOCALAPPDATA%\Impulse` บน Windows และ `~/.local/share/impulse/Local/Impulse` บน Linux เปิดโฟลเดอร์นี้ได้ที่ **ตั้งค่า > ทรัพยากร > โฟลเดอร์ข้อมูล** แล้วคลิก **เปิด**

ในนั้นเก็บการตั้งค่า ปุ่มลัด ตาราง ความคืบหน้าแผนที่ และไฟล์บันทึก การลบ `Impulse.exe` จะไม่ลบข้อมูลเหล่านี้ หากต้องการสำรอง ให้ปิด Impulse แล้วคัดลอกทั้งโฟลเดอร์ เมื่อย้ายไปพีซีเครื่องอื่นต้องลงชื่อเข้าใช้ใหม่อีกครั้ง

หากต้องการลบข้อมูลในเครื่องด้วย ให้ใช้ **ตั้งค่า > ทรัพยากร > ถอนการติดตั้ง Impulse** บน Windows

</details>

<details>
<summary>ปิดโอเวอร์เลย์ได้อย่างไร?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

ตั้งค่า **ตั้งค่า > โอเวอร์เลย์ > โหมด** เป็น **ปิด** หากต้องการเปลี่ยน[เฉพาะเกมเดียว](Overlay.md#turn-off-the-overlay) ให้ใช้ **⋯ > โหมดโอเวอร์เลย์** บนหน้าเกมนั้น

</details>

<details>
<summary>เปลี่ยนธีมได้ไหม?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

ได้ ไปที่[ตั้งค่า > หน้าตา](Appearance.md)เพื่อเลือกพรีเซ็ตหรือบันทึกธีมของคุณเอง

</details>

<details>
<summary>เพิ่มภาษาของฉันให้ได้ไหม?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

ตอนนี้เรายังไม่ได้เพิ่มภาษาใหม่ แต่คุณ[แปลหน้าตาโปรแกรมใช้ในเครื่องเองได้](Localization.md)โดยใช้ภาษาอังกฤษเป็นต้นฉบับ

</details>

<details>
<summary>สนับสนุนโปรเจกต์ได้อย่างไร?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[กดดาวให้รีโพซิทอรีหรือบริจาค](https://github.com/tweak-for-me/impulse#support) ช่วยตอบคำถามคนอื่นใน [Discord](https://discord.gg/kVZX6EBWwx) หรือส่ง[รายงานบั๊ก](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)ที่ช่วยให้เราทำซ้ำปัญหาได้

</details>
