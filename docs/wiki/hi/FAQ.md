## Impulse के बारे में
<!-- en: about-impulse d77ef485 -->

<details>
<summary>Impulse कैसे काम करता है? क्या यह Wand का पैच है?</summary>
<!-- en: how-does-impulse-work-is-it-a-wand-patch 391e5494 -->

नहीं। Impulse एक अलग ऐप है। यह Wand को पैच या बदलता नहीं है और बिना Wand ऐप के चलता है।

Impulse खुद ट्रेनर नहीं बनाता। यह दूसरों के बनाए ट्रेनर चलाता है और आपको मॉड सूची, हॉटकी, ओवरले और मैप देता है। ट्रेनर दो स्वतंत्र सोर्स से आते हैं:

- **Wand ट्रेनर** Wand के ऑनलाइन कैटलॉग से आते हैं। Impulse आपके Wand अकाउंट में साइन इन करता है, आपके गेम का ट्रेनर डाउनलोड करता है और उसे चलाता है।
- **CE टेबल** `.CT` फ़ाइलें हैं जिन्हें आप खुद ढूँढकर इम्पोर्ट करते हैं। Impulse इन्हें आपके PC पर इंस्टॉल Cheat Engine के ज़रिए चलाता है।

दोनों ही मामलों में ट्रेनर चल रहे गेम में लोड होता है और उसकी मेमोरी में हेल्थ या स्टैमिना जैसी चीज़ें बदलता है। अगर आप एक सोर्स बंद कर दें, तो केवल उसके ट्रेनर गायब होते हैं। दूसरा सोर्स काम करता रहता है।

</details>

<details>
<summary>क्या यह कानूनी है? क्या आप कुछ पैच या क्रैक करते हैं?</summary>
<!-- en: is-it-legal-do-you-patch-or-crack-anything 8dfb1cc4 -->

कोई पैचिंग या क्रैकिंग नहीं। Impulse कोई फ़ाइल नहीं बदलता और आपके अपने अकाउंट के लिए वही करता है जो आधिकारिक क्लाइंट करता है। यह एक स्वतंत्र ऐप है और किसी पब्लिशर से जुड़ा नहीं है। यह कानूनी सलाह नहीं है।

</details>

<details>
<summary>क्या मैं Linux पर Impulse चला सकता हूँ?</summary>
<!-- en: can-i-run-impulse-on-linux 752e6592 -->

हाँ, प्रयोगात्मक तौर पर, Steam और Proton के ज़रिए। [Linux गाइड](Linux.md) में Steam के साथ शुरू करने और चल रहे गेम से अटैच करने का तरीका बताया गया है।

</details>

<details>
<summary>क्या इसमें कोई टाइमर या पेड प्लान है?</summary>
<!-- en: is-there-a-timer-or-a-paid-tier 7a9ed6b7 -->

नहीं। Impulse में कोई समय सीमा या पेड फ़ीचर नहीं हैं। गेम और ट्रेनर देने वालों की अपनी शर्तें हो सकती हैं।

</details>

<details>
<summary>क्या मुझे Wand या Wand अकाउंट चाहिए?</summary>
<!-- en: do-i-need-wand-or-a-wand-account 51d6a6cf -->

आपको Wand ऐप की ज़रूरत नहीं है। Wand अकाउंट चाहिए, लेकिन केवल Wand ट्रेनर के लिए।

यहाँ “Wand” का मतलब तीन अलग-अलग चीज़ें हो सकती हैं:

| | क्या इसकी ज़रूरत है? |
|---|---|
| आपके PC पर **Wand ऐप** | **नहीं।** Impulse Wand ट्रेनर चलाने वाली कुछ ज़रूरी फ़ाइलें खुद डाउनलोड कर लेता है। अगर ऐप इंस्टॉल है, तो Impulse उसकी फ़ाइलें इस्तेमाल करता है और उन्हें बदलता नहीं है। Impulse में Wand ट्रेनर चलाते समय Wand ऐप बंद रखें। |
| **Wand अकाउंट** | **हाँ, Wand ट्रेनर के लिए।** ये Wand के सर्वर से आते हैं, जिनके लिए अकाउंट ज़रूरी है। |
| Impulse में **सेटिंग > सोर्स** के नीचे **Wand ट्रेनर** | **हाँ, Wand ट्रेनर के लिए।** यह स्विच Wand ऐप नहीं है। यह बताता है कि ट्रेनर कहाँ से आएँगे। इसे बंद कर दें तो वे सभी Impulse से गायब हो जाते हैं। |

अगर आप केवल Cheat Engine टेबल इस्तेमाल करते हैं, तो Wand से कुछ नहीं चाहिए। बस Cheat Engine इंस्टॉल होना चाहिए।

</details>

<details>
<summary>ऑफ़लाइन क्या-क्या काम करता है?</summary>
<!-- en: what-works-offline 5e0e4f3c -->

- **Cheat Engine:** Cheat Engine इंस्टॉल होने पर लोकल टेबल काम करती हैं। टेबल की अपनी स्क्रिप्ट को इंटरनेट चाहिए हो सकता है।
- **Wand:** ऑनलाइन रहते हुए ट्रेनर को एक बार चला लें। सिर्फ़ मॉड सूची खोलने से ट्रेनर डाउनलोड नहीं होता। नए वर्शन को फिर से डाउनलोड करना पड़ सकता है।
- **मैप:** ज़रूरत के क्षेत्र और ज़ूम स्तर पहले खोलकर देख लें। [पिन की फ़ोटो और वीडियो](Maps.md#download-pin-media) अलग से डाउनलोड करें।
- **मदद:** विकी ऑफ़लाइन पढ़ने के लिए **F1** दबाएँ। तस्वीरों के लिए कनेक्शन चाहिए।

सफर पर जाने से पहले बिना कनेक्शन के जाँच लें। गेम या लॉन्चर को फिर भी इंटरनेट चाहिए हो सकता है।

</details>

<details>
<summary>क्या यह मेरे गेम को धीमा करेगा?</summary>
<!-- en: will-it-slow-down-my-game 5a0546ce -->

जब कोई गेम न चल रहा हो, तब Windows पर हमने लगभग 50-60 MB RAM मापी। मैप, वीडियो और ओवरले ज़्यादा RAM इस्तेमाल कर सकते हैं। अगर फ़्रेम रेट गिर रहा है, तो [उस गेम के लिए ओवरले बंद करें](Overlay.md#turn-off-the-overlay) और उसी दृश्य की तुलना करें।

</details>

<details>
<summary>मेरे एंटीवायरस ने Impulse को फ़्लैग किया। क्या यह सुरक्षित है?</summary>
<!-- en: my-antivirus-flagged-impulse-is-it-safe 9513f685 -->

ट्रेनर चल रहे गेम की मेमोरी बदलते हैं, जिससे चेतावनी आ सकती है। इसे तुरंत गलत अलर्ट न मान लें। कुछ भी चलाने से पहले देखें कि कौन-सी फ़ाइल फ़्लैग हुई है और [अपना डाउनलोड जाँचें](Troubleshooting.md#verify-your-download)। अपना एंटीवायरस चालू रखें।

</details>

## गेम और ट्रेनर
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Impulse किन गेम को सपोर्ट करता है?</summary>
<!-- en: which-games-does-impulse-support 7aaf1c9e -->

अपने गेम, स्टोर और वर्शन से मेल खाने वाला [Wand ट्रेनर](Games-and-trainers.md#pick-a-wand-trainer) या Cheat Engine टेबल खोजें। हम ट्रेनर नहीं बनाते और न ही नए ट्रेनर के अनुरोध लेते हैं। आप [बिना ट्रेनर के भी ओवरले और मैप इस्तेमाल कर सकते हैं](Games-and-trainers.md#start-the-game-first)।

</details>

<details>
<summary>क्या मैं इसे मल्टीप्लेयर में इस्तेमाल कर सकता हूँ?</summary>
<!-- en: can-i-use-it-in-multiplayer 9bea71ce -->

Impulse का इस्तेमाल केवल सिंगल-प्लेयर में करें। बिना मॉड के भी एंटी-चीट सिस्टम ओवरले ब्लॉक कर सकता है या आपका अकाउंट बैन कर सकता है।

</details>

<details>
<summary>.CT फ़ाइल क्या है? क्या हर टेबल काम करेगी?</summary>
<!-- en: what-is-a-ct-file-will-every-table-work 4533cdb4 -->

Cheat Engine टेबल गेम के लिए कंट्रोल, वैल्यू और स्क्रिप्ट की एक फ़ाइल होती है। Impulse इसे चलाने के लिए Cheat Engine इस्तेमाल करता है। कुछ एंट्री के लिए पहले दूसरी एंट्री चालू करनी पड़ती है, कुछ को भरोसेमंद Lua कोड चाहिए होता है या वे सपोर्ट नहीं होतीं। [टेबल इम्पोर्ट करें](Cheat-Engine-tables.md)

</details>

<details>
<summary>क्या मैं Wand और .CT एक साथ चला सकता हूँ?</summary>
<!-- en: can-i-run-wand-and-a-ct-together 9cc397e0 -->

हाँ। Impulse में [पहले Wand ट्रेनर शुरू करें, फिर टेबल अटैच करें](Cheat-Engine-tables.md#use-a-table-alongside-wand)। दोनों में एक ही वैल्यू बदलने से बचें।

</details>

<details>
<summary>एक मॉड ने काम करना बंद कर दिया। इसे कौन ठीक कर सकता है?</summary>
<!-- en: a-mod-stopped-working-who-can-fix-it 240006c8 -->

बिना Impulse के वही ट्रेनर Wand में या वही टेबल Cheat Engine में आज़माएँ। अगर वहाँ भी न चले, तो उसके लेखक से संपर्क करें। अगर केवल Impulse में गड़बड़ हो रही है, तो [लॉग के साथ रिपोर्ट करें](Troubleshooting.md#report-a-bug)।

</details>

## मैप और फ़ोन
<!-- en: maps-and-phones 8790a28e -->

<details>
<summary>क्या मेरे गेम के लिए इंटरैक्टिव मैप है?</summary>
<!-- en: does-my-game-have-an-interactive-map b52bc123 -->

गेम के पेज पर मैप प्रीव्यू देखें। मैप अलग-अलग सोर्स से आते हैं, जिनमें Wand और [प्लगइन](Plugins.md) शामिल हैं। ट्रेनर होने का यह मतलब नहीं कि मैप, लाइव लोकेशन या टेलीपोर्ट भी होगा। अगर कोई मैप नहीं है, तो आप [अपना खुद का मैप बना सकते हैं](Pins-in-the-game.md#which-way-fits-my-game)।

</details>

<details>
<summary>क्या मैं Wand से अपनी मैप प्रगति रख सकता हूँ?</summary>
<!-- en: can-i-keep-my-map-progress-from-wand ab26b404 -->

हाँ। मैप खोलें और **⋯ > Wand से इम्पोर्ट करें** चुनें। यह [एक-तरफ़ा इम्पोर्ट](Map-progress.md) है, अपने-आप सिंक नहीं होता।

</details>

<details>
<summary>क्या आप कोई पुराना मैप या पिन ठीक कर सकते हैं?</summary>
<!-- en: can-you-fix-an-outdated-map-or-pin dc1dcf93 -->

मूल मैप उसका बनाने वाला (प्रोवाइडर) संभालता है। आप [पिन की अपनी कॉपी खिसका सकते हैं](Maps.md#fix-a-misplaced-pin) या किसी दूसरे खिलाड़ी के सुधार इम्पोर्ट कर सकते हैं। अगर सोर्स पर मार्कर सही है लेकिन Impulse में गलत दिख रहा है, तो कृपया [इसकी रिपोर्ट करें](Troubleshooting.md#report-a-bug)।

</details>

<details>
<summary>क्या मैं Android या iPhone पर मैप इस्तेमाल कर सकता हूँ?</summary>
<!-- en: can-i-use-maps-on-android-or-iphone 3add2c51 -->

हाँ। मोबाइल ब्राउज़र या Android ऐप में [रिमोट पैनल](Remote-panel.md) खोलें और **मैप** पर टैप करें। गेम और कोई भी ट्रेनर अभी भी आपके PC पर ही चलते हैं।

</details>

<details>
<summary>प्लगइन क्या हैं? वे कहाँ से मिलेंगे?</summary>
<!-- en: what-are-plugins-where-do-i-get-them 46891e98 outdated -->

प्लगइन कंटेंट के नए सोर्स जोड़ते हैं। [Impulse Maps Extended](Plugins.md) से MapGenie के मैप जुड़ते हैं। प्लगइन सपोर्ट अभी अल्फ़ा में है।

</details>

## सेटिंग और सहायता
<!-- en: settings-and-support 5fd93b2c -->

<details>
<summary>मैं कोई सेटिंग कैसे खोजूँ या ट्यूटोरियल फिर से कैसे चलाऊँ?</summary>
<!-- en: how-do-i-find-a-setting-or-replay-the-tutorial bb5fb312 -->

गेम, सेटिंग, एक्शन और विकी प्रश्न खोजने के लिए मुख्य विंडो में **Ctrl+K** दबाएँ। पूरा टेक्स्ट खोजने या गाइडेड टूर दोबारा चलाने के लिए **F1** दबाएँ। [उदाहरण देखें](Search-and-help.md)

</details>

<details>
<summary>Impulse मेरा डेटा कहाँ रखता है?</summary>
<!-- en: where-does-impulse-keep-my-data 223b129c -->

Windows पर `%LOCALAPPDATA%\Impulse` में और Linux पर `~/.local/share/impulse/Local/Impulse` में। फ़ोल्डर खोलने के लिए **सेटिंग > संसाधन > डेटा फ़ोल्डर** पर जाएँ और **खोलें** पर क्लिक करें।

इसमें आपकी सेटिंग, हॉटकी, टेबल, मैप प्रगति और लॉग रहते हैं। `Impulse.exe` हटाने से ये डिलीट नहीं होते। बैकअप लेने के लिए Impulse बंद करें और यह फ़ोल्डर कॉपी करें। दूसरे PC पर आपको फिर से साइन इन करना होगा।

लोकल डेटा भी हटाने के लिए Windows पर **सेटिंग > संसाधन > Impulse अनइंस्टॉल करें** इस्तेमाल करें।

</details>

<details>
<summary>मैं ओवरले कैसे बंद करूँ?</summary>
<!-- en: how-do-i-turn-off-the-overlay 1b983c81 -->

**सेटिंग > ओवरले > मोड** को **बंद** सेट करें। इसे [केवल एक गेम के लिए](Overlay.md#turn-off-the-overlay) बदलने के लिए उसके पेज पर **⋯ > ओवरले मोड** इस्तेमाल करें।

</details>

<details>
<summary>क्या मैं थीम बदल सकता हूँ?</summary>
<!-- en: can-i-change-the-theme b2c20e2b -->

हाँ। पहले से बनी थीम चुनने या अपनी थीम सेव करने के लिए [सेटिंग > दिखावट](Appearance.md) पर जाएँ।

</details>

<details>
<summary>क्या आप मेरी भाषा जोड़ सकते हैं?</summary>
<!-- en: can-you-add-my-language 43031a3a -->

अभी हम नई भाषाएँ नहीं जोड़ रहे हैं। आप अंग्रेज़ी को आधार बनाकर [इंटरफ़ेस का लोकल अनुवाद कर सकते हैं](Localization.md)।

</details>

<details>
<summary>मैं प्रोजेक्ट को सपोर्ट कैसे कर सकता हूँ?</summary>
<!-- en: how-can-i-support-the-project dc16a2d8 -->

[रिपॉज़िटरी को स्टार करें या दान दें](https://github.com/tweak-for-me/impulse#support), [Discord](https://discord.gg/kVZX6EBWwx) पर किसी की मदद करें या ऐसी [बग रिपोर्ट](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml) भेजें जिसे हम दोहरा सकें।

</details>
