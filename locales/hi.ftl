## Shared

off = बंद
on = चालू
decrease = घटाएँ
increase = बढ़ाएँ
reveal = पासवर्ड दिखाएँ
previous = पिछला
next = अगला
close = बंद करें
clear-filter = फ़िल्टर साफ़ करें
cancel = रद्द करें
done = हो गया
stop-first = पहले ट्रेनर रोकें।
# today = Today
# yesterday = Yesterday
# The same inside a sentence: read today, 14:02.
# lately-today = today, { $time }
# lately-yesterday = yesterday
# spent-hours = { $hours } h { $minutes } min
# spent-minutes = { $minutes } min
day = { $day } { $month ->
    [1] जन
    [2] फ़र
    [3] मार्च
    [4] अप्रैल
    [5] मई
    [6] जून
    [7] जुल
    [8] अग
    [9] सित
    [10] अक्टू
    [11] नव
   *[12] दिस
} { $year }
# A number's marks: between thousands, before decimals.
number-group = ,
number-decimal = .

## Tray: Windows menu words

tray-open = Impulse खोलें
tray-stop = सभी ट्रेनर रोकें
tray-overlay = ओवरले
tray-quit = बाहर निकलें

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = कोई कनेक्शन नहीं
failure-server = सर्वर ने फ़ाइल नहीं भेजी: बाद में फिर कोशिश करें
failure-no-browser = Microsoft Edge WebView2 Runtime इंस्टॉल नहीं है
failure-signed-out = साइन इन नहीं है
failure-full = जगह नहीं बची
failure-not-found = नहीं मिला
failure-unsupported = अभी सपोर्ट नहीं है
failure-setup-needed = कोई सेटिंग छूट गई है: सेटिंग, सोर्स देखें
failure-game-not-found = गेम नहीं मिला
failure-launch-failed = लॉन्चर गेम शुरू नहीं कर सका: विवरण लॉग में है
failure-not-started = गेम समय पर शुरू नहीं हुआ: इसका लॉन्चर जाँचें, फिर कोशिश करें
failure-not-running = गेम समय पर शुरू नहीं हुआ: इसे खुद शुरू करें, फिर कोशिश करें
failure-external-launch = यह ट्रेनर केवल आपके खुद शुरू किए गए गेम पर चलता है: पहले गेम शुरू करें, फिर अटैच करें दबाएँ
failure-game-exited = ट्रेनर जुड़ने से पहले गेम बंद हो गया
failure-refused = अनुरोध ठुकराया गया
failure-elevated = गेम एडमिनिस्ट्रेटर के रूप में चल रहा है: Impulse को एडमिनिस्ट्रेटर के रूप में फिर से शुरू करें
failure-protected = गेम का प्रोटेक्शन ट्रेनर को जुड़ने नहीं दे रहा
failure-needs-64 = ट्रेनर को गेम का 64-बिट बिल्ड चाहिए: वही शुरू करें
failure-needs-32 = ट्रेनर को गेम का 32-बिट बिल्ड चाहिए: वही शुरू करें
failure-load-failed = ट्रेनर गेम में लोड नहीं हो सका: विवरण लॉग में है
failure-trainer-failed = गेम में ट्रेनर शुरू नहीं हुआ: विवरण लॉग में है
failure-restart = गेम पहले से चल रहा है: उसे बंद करें, फिर यहाँ से शुरू करें
failure-internal = कुछ गड़बड़ हुई: विवरण लॉग में है
failure-place = { $why }: सेटिंग, सोर्स देखें

## Page

catalog-failed-tag = [ कैटलॉग नहीं ]
catalog-failed = गेम कैटलॉग उपलब्ध नहीं है
catalog-failed-body = यह डाउनलोड नहीं हो सका: { $why }। Impulse अगली बार शुरू होने पर फिर कोशिश करेगा।
trouble-network-blocked-title = Impulse इंटरनेट से ब्लॉक है
trouble-network-blocked = कोई फ़ायरवॉल या एंटीवायरस इसे ब्लॉक कर रहा है (Windows त्रुटि 10013)। वहाँ Impulse.exe को अनुमति दें, फिर Impulse फिर से शुरू करें।
library-filter = फ़िल्टर करें
picker-filter = गेम का नाम
picker-find-filter = गेम, सेटिंग या कार्रवाई
page-search-everything = सब कुछ खोजें
page-search-key = Ctrl K
page-add-game = गेम जोड़ें
page-get-on = { $store } पर पाएँ
page-add-manually = गेम मैन्युअली जोड़ें...
# home-desktop = Desktop
# home-open = Open { $name }
# home-hold = Hold
# home-key-open = Enter
# home-key-back = Esc
# home-key-x = Ctrl Enter
# home-key-y = Shift Enter
page-admin = एडमिनिस्ट्रेटर के रूप में चल रहा है: एडमिनिस्ट्रेटर वाले गेम भी अटैच होंगे
page-overlay = ओवरले
page-process = प्रोसेस
page-overlay-mode = ओवरले मोड
page-hotkeys = हॉटकी
page-inherited = { $value } · डिफ़ॉल्ट
page-star = पसंदीदा में जोड़ें
page-unstar = पसंदीदा से हटाएँ
page-hide = सूची से छिपाएँ
page-unhide = सूची में दिखाएँ
page-hidden = { $name } सूची से छिपाया गया
page-folder = गेम का फ़ोल्डर खोलें
page-launcher = { $launcher } में खोलें
page-source = गेम विकल्प
page-menu-game = गेम
page-game-source = गेम सोर्स
page-engines = इंजन
page-tab-none = कोई नहीं
page-tab-mods = { $count } मॉड
page-tables = टेबल
page-tables-yours = आपकी टेबल
# page-tables-named = { $count ->
#     [one] { $count } of your tables has its name. A table may not fit every game version.
#    *[other] { $count } of your tables have its name. A table may not fit every game version.
# }
# page-tables-with-name = With its name
# page-table-use = Use
# page-tables-choose = Choose from your tables…
# page-tables-all-yours = All your tables
# page-table-used = { $name } is this game's table now
# choose-title = Choose a table for { $game }
# choose-filter = filter by name, file or game
# choose-several = Ctrl or Shift picks several
# choose-add = { $count ->
#     [one] Add { $count } table
#    *[other] Add { $count } tables
# }
# choose-first = { $name } is used now, the other waits in the game's list
# choose-none = { $count ->
#     [one] Your table does not match { $query }
#    *[other] None of your { $count } tables matches { $query }
# }
# choose-none-hint = Names, files and games were searched, not what is inside a table
# choose-plugin = From a plugin
page-table-import = टेबल इम्पोर्ट करें…
page-table-all = सभी टेबल
page-table-settings = सेटिंग
page-table-remove = इस गेम से हटाएँ
page-table-none = अभी कोई टेबल नहीं
page-table-yours = आपकी फ़ाइल
page-table-removed = { $name } को इस गेम से हटाया गया
page-undo = पहले जैसा करें
page-table-mods = { $count } मॉड
page-table-wait = { $count } प्रतीक्षा में
page-as-settings = सेटिंग के अनुसार
page-custom = कस्टम
page-live = लाइव
page-active = { $active }/{ $total } चालू
page-idle = निष्क्रिय
page-log = लॉग
page-hotkeys-on = हॉटकी चालू
page-hotkeys-off = हॉटकी बंद
disclaimer-title = शुरू करने से पहले
disclaimer-lead = Impulse आपके { $sources } अकाउंट के लिए एक अनौपचारिक ऐप है, जिसे { $sources } ने न तो बनाया है और न ही समर्थन दिया है।
disclaimer-does = Impulse क्या करता है
disclaimer-does-sign-in = आपके अकाउंट में साइन इन करता है।
disclaimer-does-ask = { $sources } से आपके गेम, ट्रेनर और मैप लाता है।
disclaimer-does-download = Wand के अनुपलब्ध कॉम्पोनेंट तभी डाउनलोड करता है जब आप 'डाउनलोड करें' दबाते हैं।
disclaimer-does-local = आपका साइन-इन और सेटिंग इसी PC पर रखता है।
disclaimer-not = Impulse क्या नहीं करता
disclaimer-not-password = आपका पासवर्ड सेव नहीं करता और न ही { $sources } के अलावा कहीं भेजता है।
disclaimer-not-change = आपके अकाउंट या आपके { $sources } ऐप में कोई बदलाव नहीं करता।
disclaimer-not-analytics = कोई एनालिटिक्स इकट्ठा नहीं करता और न ही आपके बारे में डेवलपर्स को कुछ भेजता है।
disclaimer-ban-risk = ऑनलाइन गेम में ट्रेनर और टेबल से आपका अकाउंट बैन हो सकता है। टेबल केवल सिंगल-प्लेयर के लिए हैं। इनका इस्तेमाल अपने जोखिम पर करें।
disclaimer-everyone = सभी के लिए
disclaimer-account = आपका { $sources } अकाउंट
disclaimer-turn-off = बंद करें
disclaimer-understand = मुझे समझ आ गया
first-step-engines = इंजन
first-step-agree = सहमति
first-step-setup = सेटअप
engines-title = Impulse को क्या चलाना चाहिए?
engines-body = कोई एक या दोनों चुनें। इसे बाद में सेटिंग, सोर्स से बदला जा सकता है; जो इंजन बंद रहेगा उसका कुछ भी डाउनलोड नहीं होगा और न ही दिखेगा।
engines-needs = ज़रूरी चीज़ें
first-overlay = मॉड, मैप और सूचनाएँ सीधे गेम में, बिना Alt+Tab के। बाद में इसे सेटिंग, ओवरले से चालू या बंद कर सकते हैं।
first-overlay-needs = एक छोटी DLL जिसे Impulse डाउनलोड करके आपके गेम में लोड करता है। एंटीवायरस इसके बारे में पूछ सकता है।
engines-both = दोनों: हर गेम में दोनों के बीच स्विच हो सकता है
first-setup-title = सेटअप
first-continue = जारी रखें
first-back = वापस
first-finish = पूरा करें
first-finish-without = इसके बिना पूरा करें
first-folder-pick = इसका फ़ोल्डर चुनें...
first-folder-change = दूसरा फ़ोल्डर चुनें...
first-sign-in = { $sources } में साइन इन करें
first-signed-in = { $name } के रूप में साइन इन
disclaimer-accept = मैं सहमत हूँ
disclaimer-exit = बाहर निकलें
signed-out-title = साइन-इन विफल
signed-out-body = Impulse, { $sources } में साइन इन नहीं कर सका। पक्का करें कि यह इस PC पर इंस्टॉल और साइन इन है और आप ऑनलाइन हैं, फिर कोशिश करें। इसके बिना ट्रेनर लोड नहीं होंगे।
signed-out-no-browser = Impulse, Microsoft Edge WebView2 Runtime के ज़रिए { $sources } से जुड़ता है, और यह इस PC पर इंस्टॉल नहीं है। इसे इंस्टॉल करके फिर कोशिश करें। इसके बिना ट्रेनर लोड नहीं होंगे।
signed-out-get-browser = WebView2 पाएँ
signed-out-retry = फिर कोशिश करें
signed-out-why = कारण: { $why }
signed-out-trying = साइन इन हो रहा है…
signed-out-close = बंद करें
signed-out-form-title = साइन इन करें
signed-out-unofficial = अनौपचारिक साइन-इन
signed-out-form-body = Impulse को { $sources } ने नहीं बनाया है। आपका पासवर्ड केवल { $sources } को जाता है और सेव नहीं होता।
signed-out-login = ईमेल या यूज़रनेम
signed-out-password = पासवर्ड
signed-out-sign-in = साइन इन करें
signed-out-confirm = छोटी विंडो में पुष्टि करें कि आप इंसान हैं
signed-out-no-account = अकाउंट नहीं है?
signed-out-sign-up = नया बनाएँ
signed-out-reset = पासवर्ड भूल गए?
signed-out-adopt = इस PC पर मौजूद { $sources } का साइन-इन इस्तेमाल करें
signed-out-or-off = या इसे सेटिंग में बंद करें
setup-title = कॉम्पोनेंट
setup-title-missing = अनुपलब्ध
setup-body = साइन इन करने और ट्रेनर चलाने के लिए Impulse को इनकी ज़रूरत है।
setup-missing = इस PC पर नहीं है
setup-download = डाउनलोड करें
setup-update = { $version } पर अपडेट करें
setup-cancel = रद्द करें
setup-retry = फिर कोशिश करें
setup-why = कारण: { $why }
setup-installing = इंस्टॉल हो रहा है…
setup-progress = { $total } में से { $done } MB
setup-progress-open = { $done } MB
setup-checking = जाँच हो रही है…
setup-version = वर्शन
setup-here = इस PC पर
page-minimize = छोटा करें
page-maximize = बड़ा करें
page-restore = रीस्टोर करें

## Library

library-favorites = पसंदीदा
library-games = गेम
library-hidden = छिपे हुए
library-show-hidden = छिपे हुए गेम दिखाएँ
library-no-match = कोई गेम मेल नहीं खाता
library-filtered = { $total } में से { $shown }
library-no-trainers = ट्रेनर फ़िल्टर से छिपे हुए हैं
library-show-all = सभी गेम शामिल करें
library-add = जोड़ें
library-add-game = गेम जोड़ें
library-resize = गेम सूची का आकार बदलें
library-live = लाइव
library-waiting = प्रतीक्षा में
library-outdated = शायद न चले
library-no-trainer = कोई ट्रेनर नहीं
library-engine-count = { $engine } { $count }
library-menu = सूची विकल्प
library-actions = गेम कार्रवाइयाँ
library-sort = क्रम
library-sort-played = आखिरी बार खेला
library-played-on = आखिरी बार खेला: { $date }
library-sort-most = सबसे ज़्यादा खेला
library-sort-name = नाम A-Z
library-sort-name-back = नाम Z-A
library-trainer-only = केवल ट्रेनर वाले गेम
library-scanning-tag = [ स्कैन हो रहा है ]
library-scanning = इंस्टॉल किए गए गेम खोजे जा रहे हैं
library-scanning-body = गेम कैटलॉग और आपके लॉन्चर पढ़े जा रहे हैं।
library-empty-tag = [ कोई गेम नहीं ]
library-empty = कोई इंस्टॉल किया गया गेम नहीं मिला
library-empty-body = Impulse उन गेम को Steam, Epic, GOG, Ubisoft, Xbox, Rockstar, EA और Amazon Games में ढूँढता है जिनके लिए ट्रेनर मौजूद हैं।
library-source-own = अपनी .exe
library-source-show = फ़ोल्डर में दिखाएँ
library-source-add = .exe जोड़ें
library-source-change = .exe बदलें
library-source-remove = .exe हटाएँ
library-source-trainer = ट्रेनर बदलें...
library-source-own-trainer = इसका अपना ट्रेनर
library-source-import = { $name } इम्पोर्ट करें...
library-import-pick = फ़ाइल चुनें
library-imported = अब { $name } इस गेम का ट्रेनर है
library-held = चल रहा गेम इसका इस्तेमाल कर रहा है
import-title = { $name } इम्पोर्ट हो रहा है
import-replace-title = { $name } को बदलें?
import-done = { $name } इम्पोर्ट हो गया
import-unlinked = { $name } इम्पोर्ट हो गया, इसे इस गेम का ट्रेनर सेट नहीं किया गया
import-failed = इम्पोर्ट नहीं हुआ
import-replace-failed = नई फ़ाइल का इस्तेमाल नहीं हुआ
import-copied = { $total } में से { $done }
import-holds = इसमें क्या है
import-wait-hint = उनकी स्क्रिप्ट चालू होने पर सेट किए जा सकेंगे
import-hotkeys = { $count ->
    [one] फ़ाइल से { $count } हॉटकी
   *[other] फ़ाइल से { $count } हॉटकी
}
import-hotkeys-hint = इन्हें किसी भी ट्रेनर की तरह दोबारा सेट करें
# outdated, English now: Single-player only: tables write into the game's memory.
import-single = केवल सिंगल-प्लेयर: यह गेम की मेमोरी में लिखती है।
# import-many-done = { $count ->
#     [one] { $done } of { $count } file imported
#    *[other] { $done } of { $count } files imported
# }
# import-many-title = Import tables
# import-many-code = { $mods }. Its code is off until you trust it
# import-many-into = Into the group
# import-many-here = Already in your tables, left where it is
# import-many-joined = They are in { $game }'s list now.
# import-many-more = Choose more files
# import-many-close = Done
import-checked = { $file } की जाँच हो गई।
import-mods = मॉड
import-added = { $count } जोड़े गए
import-removed = { $count } हटाए गए
import-kept = { $count } रखे गए
import-yours = आपका
import-yours-kept = रखे गए मॉड की हॉटकी, पिन और कलेक्शन बने रहेंगे
import-serves = { $count ->
    [one] यह { $count } गेम के लिए है
   *[other] यह { $count } गेम के लिए है
}
import-replace = बदलें
import-replaced = { $name } बदली गई
import-stays = { $name } पहले जैसी ही रहेगी।
import-another = दूसरी फ़ाइल चुनें
import-more = { $names } और { $count } अन्य
sources-tables-empty = अभी कोई टेबल नहीं
# outdated, English now: Import .CT files, several at once if you like, or drop them here. A table can be used for any of your games.
sources-tables-empty-hint = किसी गेम के Cheat Engine टैब से इम्पोर्ट करें, या विंडो पर .CT फ़ाइल ड्रॉप करें।
# group-new = New group
# group-new-option = New group…
# group-import-into = Import into { $group }
# group-your-games = Your games
# group-none = No group
# group-new-takes = { $count ->
#     [one] { $count } table goes in
#    *[other] { $count } tables go in
# }
# group-new-named = A group named “{ $name }”
# group-new-no-game = For no game
# group-new-hint = Enter makes it, Esc drops it
# group-import = Import into it…
# group-rename = Rename
# group-game = Its game
# group-ungroup = Ungroup
# group-stays = Tables stay
# group-joins = They join the game's list too
# group-drop = { $count ->
#     [one] Drop to import { $count } file here
#    *[other] Drop to import { $count } files here
# }
# group-empty = Drop tables here
# your-tables-filter = filter
# your-tables-col-name = Table
# your-tables-col-mods = Mods
# your-tables-col-code = Code
# your-tables-col-used = Used by
# your-tables-col-imported = Imported
# your-tables-in-use = In use
# your-tables-running = Running
# your-tables-use-it = Use it
# your-tables-no-game = No game
# your-tables-games = { $count ->
#     [one] { $count } game
#    *[other] { $count } games
# }
# your-tables-use-for = Use for a game…
# your-tables-move = Move to group
# your-tables-rename = Rename
# your-tables-selected = { $count ->
#     [one] { $count } selected
#    *[other] { $count } selected
# }
# your-tables-delete-many = { $count ->
#     [one] Delete { $count } table?
#    *[other] Delete { $count } tables?
# }
# your-tables-delete-many-goes = Their pins, hotkeys and collections go with them. The files on your disk stay.
# your-tables-shared = Games that share a table share its pins, hotkeys and collections.
sources-table-serves = { $games } के लिए
sources-table-serves-none = अभी किसी गेम के लिए नहीं
sources-table-replace = नई फ़ाइल से बदलें
sources-table-show = फ़ाइल दिखाएँ
sources-table-delete = हटाएँ
sources-table-delete-title = { $name } हटाएँ?
sources-table-delete-serves = { $count ->
    [one] यह { $games } के लिए है।
   *[other] यह { $count } गेम के लिए है: { $games }।
}
sources-table-delete-serves-none = यह अभी किसी गेम के लिए नहीं है।
sources-table-delete-goes = इसके पिन, हॉटकी और कलेक्शन भी हट जाएँगे। आपके डिस्क की फ़ाइल बनी रहेगी।
sources-table-not-deleted = हटाया नहीं जा सका: { $why }
# outdated, English now: Trusted
sources-table-code-trusted = कोड भरोसेमंद है
# outdated, English now: Off
sources-table-code-off = कोड बंद है
# sources-table-code-none = None
sources-table-code-trust = इसके कोड पर भरोसा करें
sources-table-code-keep-off = इसका कोड बंद रखें
sources-table-code-failed = बदलाव नहीं हुआ: { $why }
code-title = यह टेबल अपना खुद का कोड चलाती है
code-cheats = इसे चलाने वाले रिकॉर्ड
code-more = और { $count } अन्य
code-hint = हर टेबल के लिए एक बार पूछा जाता है। बंद रखने पर ये 'सपोर्ट नहीं है' के रूप में दिखते हैं। इसे सेटिंग, सोर्स में बदलें।
code-keep-off = इन्हें बंद रखें
code-trust = इस टेबल पर भरोसा करें
library-source-version = वर्शन
library-version-current-latest = नवीनतम
library-version-newest = { $date } (नवीनतम)
library-version-undated = बिना तारीख
library-version-loading = लोड हो रहा है...
library-version-none = कोई वर्शन सूचीबद्ध नहीं
library-version-reset = नया ट्रेनर आ गया है: आपका चुना हुआ वर्शन रीसेट कर दिया गया

## Picker

picker-title = गेम जोड़ें
picker-owned = एक से ज़्यादा गेम मेल खाते हैं: इनमें से कौन-सा है?
picker-unowned = कैटलॉग का कोई गेम मेल नहीं खाता: नाम से खोजें
picker-in-library = { $store }  लाइब्रेरी में है
picker-prompt = गेम की .exe फ़ाइल चुनें
picker-trainer-title = ट्रेनर चुनें
picker-trainer = पहले इसके दूसरे स्टोर, फिर नाम से: किसी दूसरे बिल्ड का ट्रेनर शायद न चले
picker-in-use = इस्तेमाल में
picker-find-title = खोजें
picker-find = गेम, सेटिंग और कार्रवाइयाँ · चुनने के लिए ↑ ↓, खोलने के लिए Enter
picker-switch = { $engine } पर स्विच करें
picker-recent = हालिया
picker-none = कुछ नहीं मिला
add-program = प्रोग्राम
add-trainer = ट्रेनर
add-change = बदलें
add-yes = जोड़ें
add-named-catalog = कैटलॉग से नाम: { $name }
add-named-folder = फ़ोल्डर से नाम: { $name }
add-match-name = { $engine }: { $name }
add-match = कैटलॉग का मिलान
add-no-trainer = अभी कोई ट्रेनर नहीं
add-in-library = आपकी लाइब्रेरी में
add-find = कैटलॉग में खोजें...
add-find-hint = कुछ मेल नहीं खाया: नाम से चुनें
add-import-hint = आपके द्वारा डाउनलोड की गई { $files } फ़ाइल
add-none = अभी कोई नहीं
add-none-hint = बाद में इसके पेज पर जोड़ें

## Drop

drop-import = इम्पोर्ट करने के लिए छोड़ें
drop-import-for = { $game } के लिए { $kind }
drop-open = पहले कोई गेम खोलें
drop-busy = पहले ट्रेनर रोकें
drop-open-for = फिर { $kind } यहाँ छोड़ें
drop-add = गेम जोड़ने के लिए छोड़ें
drop-refused = एक फ़ाइल छोड़ें: { $types }

## Cheats

cheats-failed-tag = [ डेटा नहीं ]
cheats-failed = चीट सूची डाउनलोड नहीं हुई
cheats-failed-body = यह डाउनलोड नहीं हो सकी: { $why }। जब आप गेम खोलेंगे, Impulse फिर कोशिश करेगा।
cheats-filter = मॉड, पथ या हॉटकी खोजें
cheats-all = सभी
cheats-layout = लेआउट
cheats-auto = ऑटो
cheats-list = सूची
cheats-grid = ग्रिड
cheats-collection = कलेक्शन
cheats-toggle = टॉगल
cheats-reveal = सूची में इसकी जगह दिखाएँ
cheats-match = { $name } { $count }
cheats-state = मान / स्थिति
cheats-filter-key = Ctrl F
cheats-pinned = पिन किए गए
cheats-kept = पहली बार डाउनलोड के बाद यह डिस्क पर सेव रहती है।
cheats-notes = खेलने से पहले पढ़ें
cheats-no-trainer-tag = [ ट्रेनर नहीं ]
cheats-no-trainer = { $game } के लिए अभी कोई ट्रेनर नहीं है
cheats-no-trainer-body = इस गेम के लिए अभी कोई ट्रेनर नहीं है। जैसे ही कोई ट्रेनर आएगा, Impulse इसे आपकी लाइब्रेरी में दिखा देगा।
cheats-unread = { $game } की इस कॉपी के लिए कोई ट्रेनर नहीं है
cheats-unread-body = ट्रेनर मौजूद है, लेकिन { $file } गेम के फ़ोल्डर में नहीं है या पढ़ी नहीं जा सकती। गेम की फ़ाइलें उसके लॉन्चर में जाँचें।
cheats-unread-linux = ट्रेनर को Windows वर्शन चाहिए, लेकिन { $file } गेम के फ़ोल्डर में नहीं है या पढ़ी नहीं जा सकती। अगर आपके पास नेटिव Linux वर्शन है, तो Steam में गेम का Properties > Compatibility खोलें, Impulse या कोई दूसरा Proton टूल फ़ोर्स करें और Steam को गेम फिर से डाउनलोड करने दें। अगर आप पहले से Proton इस्तेमाल कर रहे हैं, तो गेम की फ़ाइलें वेरिफ़ाई करें।
cheats-other-store = इस स्टोर के लिए अभी कोई ट्रेनर नहीं है, लेकिन इसके { $store } रिलीज़ के लिए एक मौजूद है। अलग-अलग स्टोर के बिल्ड अलग हो सकते हैं, इसलिए हो सकता है यह आपके गेम पर न चले।
cheats-use-trainer = { $store } ट्रेनर इस्तेमाल करें
cheats-other-trainer = अन्य ट्रेनर...
cheats-not-installed = इंस्टॉल नहीं है · इसके मॉड इस्तेमाल करने के लिए गेम जोड़ें
cheats-loading-tag = [ लोड हो रहा है ]
cheats-loading = चीट सूची लोड हो रही है
# Optional selector: $count
cheats-shown = { $shown } मॉड
cheats-filtered = { $total } में से { $shown } मॉड
cheats-hidden = सूची विकल्प · { $count } छिपे
cheats-clashes = { $count ->
    [one] सूची विकल्प · { $count } हॉटकी टकराती है
   *[other] सूची विकल्प · { $count } हॉटकी टकराती हैं
}
cheats-all-hidden = सभी कैटेगरी छिपी हुई हैं
cheats-no-visible-match = दिखने वाली कैटेगरी में कोई मिलान नहीं
cheats-no-match = फ़िल्टर से कोई मॉड मेल नहीं खाता
cheats-no-pinned = कोई पिन किया हुआ मॉड मेल नहीं खाता
cheats-no-active = कोई चालू मॉड मेल नहीं खाता
cheats-no-saved = कोई सेव किया हुआ मॉड मेल नहीं खाता
cheats-retired = अपडेट बंद ट्रेनर
cheats-retired-body = इसे अब अपडेट नहीं मिलते और हो सकता है यह गेम के केवल पुराने वर्शन पर चले।
cheats-refused = { $count ->
    [one] { $count } मॉड लागू नहीं हुआ: हो सकता है ट्रेनर इस गेम वर्शन के लिए न हो
   *[other] { $count } मॉड लागू नहीं हुए: हो सकता है ट्रेनर इस गेम वर्शन के लिए न हो
}
cheats-refused-body = इस सेशन के लिए इन्हें नीचे चिह्नित किया गया है।
cheats-refused-show = उन्हें दिखाएँ
cheats-refused-all = सभी दिखाएँ
cheats-set = सेट करें
cheats-add = जोड़ें
cheats-apply = लागू करें
cheats-choose = चुनें…
cheats-set-done = ठीक
cheats-send = भेजें
cheats-actions = कार्रवाइयाँ
cheats-sent = भेजा गया
cheats-game = गेम
cheats-game-tip = गेम में: { $value }
cheats-sent-tip = भेजा गया: { $value }
cheats-value = मान
cheats-text = टेक्स्ट
cheats-bytes = हेक्स बाइट्स
cheats-not-applied = लागू नहीं हुआ
cheats-execute = लागू करें
cheats-execute-done = लागू हुआ
cheats-save = सेव करें
# Optional selector: $count
cheats-saved = { $saved } सेव
cheats-save-tip = खेलते समय जो मॉड चालू रहते हैं, वे अगली बार भी चालू मिलेंगे।
cheats-unsaved = ट्रेनर इस मॉड को 'सेव करें' में रखने नहीं देता।
cheats-never-save = कभी सेव न करें
cheats-never-saved = आपने 'सेव करें' को यह मॉड छोड़ने के लिए कहा है।
cheats-unsave = सेव किए हुए से हटाएँ
cheats-reset = रीसेट करें
cheats-reset-all = सब रीसेट करें
cheats-clear-saved = सेव किए साफ़ करें
cheats-menu = सूची विकल्प
cheats-menu-categories = कैटेगरी
cheats-menu-keyboard = कीबोर्ड
cheats-menu-numpad = नमपैड कुंजियाँ Alt + अंकों पर ले जाएँ
cheats-numpad-moved = { $count ->
    [one] { $count } कुंजी नमपैड से बदली गई
   *[other] { $count } कुंजियाँ नमपैड से बदली गईं
}
cheats-menu-reset-hotkeys = हॉटकी रीसेट करें
cheats-menu-reset-filters = सभी कैटेगरी दिखाएँ
cheats-reset-hotkeys-ask = { $name } के लिए आपकी सेट की गई हर कुंजी ट्रेनर की अपनी कुंजी पर लौट जाएगी।
cheats-menu-unset-hotkeys = सभी हॉटकी हटाएँ
cheats-unset-hotkeys-ask = { $name } की कोई भी कुंजी सेट नहीं रहेगी, ट्रेनर की अपनी भी नहीं।
cheats-collection-empty = खाली है: जोड़ने के लिए मॉड पर राइट-क्लिक करें, या एडिट करें दबाएँ
cheats-edit = एडिट करें
cheats-delete = हटाएँ
cheats-name-field = नाम
cheats-cancel = रद्द करें
cheats-name = नाम
cheats-icon = आइकन
cheats-color = रंग
cheats-look = रंग और आइकन
cheats-create = बनाएँ
cheats-collect-live = { $count ->
    [one] चालू मॉड जोड़ें
   *[other] { $count } चालू मॉड जोड़ें
}
cheats-collection-with = { $count ->
    [one] { $count } मॉड के साथ
   *[other] { $count } मॉड के साथ
}
cheats-edited = { $count ->
    [one] { $count } मॉड · गेम में कोई बदलाव नहीं
   *[other] { $count } मॉड · गेम में कोई बदलाव नहीं
}
cheats-take = गेम से लें
cheats-take-tip = अभी चालू मॉड और उनके मान
cheats-done = हो गया
cheats-only-shown = केवल दिखाया जाता है
cheats-activate = चालू करें
cheats-turn-off = बंद करें
cheats-start-first = पहले गेम शुरू करें
cheats-delete-collection = कलेक्शन हटाएँ
cheats-delete-collection-ask = { $name } हटाएँ? इसके मॉड पहले जैसे ही रहेंगे।
cheats-collections = कलेक्शन
cheats-several = { $name } ({ $count })
cheats-leave = { $name } से हटाएँ
cheats-new-collection = नया कलेक्शन
cheats-new-collection-of = नया कलेक्शन…
cheats-pin = पिन करें
cheats-unpin = अनपिन करें
cheats-waits = पहले { $name } चालू करें
cheats-unsupported = सपोर्ट नहीं है
cheats-on = { $count } चालू
cheats-unsupported-fold = { $count } सपोर्ट नहीं हैं: { $kinds }
cheats-unsupported-count = { $count } सपोर्ट नहीं हैं
cheats-table-title = { $game } के लिए कोई टेबल नहीं
cheats-table-drop = या विंडो पर फ़ाइल छोड़ें
cheats-table-imported = { $day } को इम्पोर्ट किया गया
cheats-table-work = { $count } काम करते हैं
cheats-table-wait = { $count } स्क्रिप्ट के इंतज़ार में

## Hotkeys

hotkeys-press-keys = कुंजियाँ दबाएँ
hotkeys-off = बंद
hotkeys-in-game = गेम में
hotkeys-global = हर जगह
hotkeys-enabled = हॉटकी
hotkeys-enabled-hint = खेलते समय ट्रेनर की हॉटकी
hotkeys-works-in = कहाँ काम करें
hotkeys-works-in-hint = गेम में: केवल तभी जब गेम स्क्रीन के सामने हो
hotkeys-bind-hint = Esc रद्द · Bksp डिफ़ॉल्ट · Del हटाएँ
hotkeys-bind-hint-required = Esc रद्द · Bksp डिफ़ॉल्ट
hotkeys-clash-tip = इससे यह भी चलता है: { $names } · ठीक करने के लिए राइट-क्लिक करें
hotkeys-also-fires = इससे यह भी चलता है: { $names }
hotkeys-conflict = हॉटकी: टकराव
hotkeys-special = हॉटकी: ब्लॉक या होल्ड चालू
hotkeys-conflict-special = हॉटकी: टकराव · ब्लॉक या होल्ड चालू
hotkeys-menu = हॉटकी
hotkeys-change = कुंजियाँ बदलें
hotkeys-unset = हटाएँ
hotkeys-default = डिफ़ॉल्ट: { $keys }
hotkeys-none = कोई नहीं
hotkeys-unset-other = { $name } हटाएँ
hotkeys-block = गेम तक न जाने दें
hotkeys-blocked-tip = यह कुंजी गेम को नहीं मिलती
hotkeys-hold = केवल दबाए रखने पर
hotkeys-held-tip = केवल दबाए रखने तक चालू
hotkeys-blocked-held-tip = केवल दबाए रखने तक चालू · यह कुंजी गेम को नहीं मिलती
hotkeys-app = ऐप की हॉटकी
hotkeys-app-hint = ओवरले और मैप की कुंजियाँ
hotkeys-group-pins = मैप पिन
hotkeys-pin-here-hint = जहाँ आप खड़े हैं वहाँ एक पिन लगाती है
hotkeys-pin-shot-hint = जहाँ आप खड़े हैं वहाँ स्क्रीनशॉट के साथ एक पिन लगाती है
hotkeys-pin-there-hint = जहाँ पिन लगेगा वह जगह दिखाती है, दोबारा दबाने तक
# outdated, English now: puts the pin where the ring is
hotkeys-pin-put-hint = जहाँ रिंग है वहाँ पिन लगाती है, यह कुंजी गेम को नहीं मिलती
hotkeys-reset-app = ऐप हॉटकी रीसेट करें
hotkeys-reset-app-ask = ऐप की हर हॉटकी अपने डिफ़ॉल्ट पर लौट जाएगी।
hotkeys-unset-app = ऐप हॉटकी हटाएँ
hotkeys-unset-app-ask = ओवरले की कुंजी के अलावा ऐप की कोई भी हॉटकी सेट नहीं रहेगी।
hotkeys-button = हॉटकी
hotkeys-set-to = { $value } पर सेट करें
hotkeys-toggle-values = { $first } ↔ { $second } बदलें
hotkeys-second-value = दूसरा मान
hotkeys-add-value = मान की कुंजी जोड़ें
hotkeys-remove = हटाएँ
hotkeys-bind-hint-value = Esc रद्द · Del हटाएँ

## Trainer

trainer-none = कोई ट्रेनर नहीं
trainer-mods = { $count ->
    [one] { $count } मॉड
   *[other] { $count } मॉड
}
trainer-from = { $store } ट्रेनर
trainer-from-tip = { $store } रिलीज़ के लिए बना है। अलग-अलग स्टोर के बिल्ड अलग होते हैं, इसलिए हो सकता है यह आपके गेम पर न चले।
trainer-version = v{ $version }
trainer-version-unknown = वर्शन अज्ञात
trainer-not-installed = इंस्टॉल नहीं है
trainer-outdated = ट्रेनर शायद पुराना है
trainer-outdated-body = यह आपके गेम के बिल्ड से मेल नहीं खाता, फिर भी काम कर सकता है। ट्रेनर के अपडेट { $provider } से आते हैं और Impulse उन्हें अपने आप ले लेता है।
trainer-sessions = { $count ->
    [one] { $count } सेशन
   *[other] { $count } सेशन
}
trainer-played-min = { $count } मिनट खेला
# Optional selector: $count
trainer-played-hours = { $hours } घंटे खेला

## Run

run-conflict-title = दोनों ट्रेनर इस्तेमाल करें?
run-conflict-body = एक ही चीज़ बदलने वाले मॉड आपस में टकरा सकते हैं। हर मॉड का केवल एक ही वर्शन चालू करें।
run-incompatible = ये इंजन एक साथ नहीं चल सकते।
run-first-only = पहले यह ट्रेनर शुरू करें। इसे खुद गेम लॉन्च करना होता है।
run-needs-launch = इस ट्रेनर को गेम खुद शुरू करना होता है। यह Linux पर काम नहीं करता।
run-switching = कोई इंजन चालू या बंद हो रहा है, थोड़ी देर में फिर कोशिश करें
run-preparing = ट्रेनर तैयार हो रहा है
run-launching = गेम शुरू हो रहा है
run-waiting = गेम की प्रतीक्षा हो रही है
run-waiting-for = { $exe } की प्रतीक्षा हो रही है
run-process-choose = प्रोसेस चुनें
run-process-auto = ऑटो
run-process-running = चल रहे प्रोग्राम
run-process-none = विंडो वाला कोई प्रोग्राम नहीं
run-attaching = ट्रेनर लोड हो रहा है
run-stopping = ट्रेनर रुक रहा है
run-stop = रोकें
run-launch = लॉन्च + अटैच
run-play = खेलें
run-play-alone = मॉड के बिना शुरू करें
run-attach = अटैच करें
run-start-game = गेम शुरू करें
run-start-first = पहले गेम शुरू करें, फिर अटैच करें
run-quit-first = Impulse से बाहर निकलें, गेम शुरू करें, फिर गेम चलते समय Impulse खोलें
run-running = { $exe } चल रही है
run-enter = Enter
run-session = सेशन
run-last-session = पिछला सेशन
run-active = चालू
run-hotkeys = हॉटकी
run-idle = ट्रेनर निष्क्रिय · लॉन्च के बाद कंट्रोल खुलेंगे
run-unconfirmed-title = गेम अपडेट हुआ
run-unconfirmed-body = यह बिल्ड ट्रेनर के सपोर्ट वाले वर्शन से नया है, इसलिए ट्रेनर अपडेट होने तक हो सकता है कुछ मॉड काम न करें। फिर भी खेलें?
run-unconfirmed-skip = हमेशा खेलें
run-ask-cancel = रद्द करें
run-unconfirmed-play = फिर भी खेलें
run-unconfirmed-ask = गेम अपडेट पर पूछें
run-unconfirmed-ask-hint = जब गेम अपने ट्रेनर से नया हो तो लॉन्च करने से पहले पूछें
run-elevate-title = गेम एडमिनिस्ट्रेटर के रूप में चल रहा है
run-elevate-body = इससे जुड़ने के लिए, इसकी हॉटकी और ओवरले सहित, Impulse को भी एडमिनिस्ट्रेटर के रूप में चलाना होगा।
run-elevate-restart = एडमिनिस्ट्रेटर के रूप में फिर से शुरू करें
run-restart-title = पहले गेम बंद करें
run-restart-body = यह ट्रेनर केवल तभी काम करता है जब Impulse गेम शुरू करता है। गेम बंद करें, फिर इसे यहाँ से लॉन्च करें।
run-risk-title = इस गेम में एंटी-चीट है
run-risk-body = इसकी फ़ाइलें गेम के फ़ोल्डर में हैं। Impulse गेम की मेमोरी पढ़ता है, और इसका ओवरले गेम के अंदर दिख सकता है: एंटी-चीट इसके लिए आपका अकाउंट बैन कर सकता है। केवल ऑफ़लाइन खेलें। अपने जोखिम पर जारी रखें?
run-rival-wait = { $app } के बंद होने का इंतज़ार है
run-rival-close = { $app } बंद करें
run-rival-elevated = { $app } एडमिनिस्ट्रेटर के रूप में चल रहा है: इसे खुद बंद करें, फिर दोबारा लॉन्च करें
run-unstopped = गेम फिर से शुरू होने तक हो सकता है मॉड चालू रहें
run-ended = सेशन रुक गया: { $why }

## Map

teleport-failed = टेलीपोर्ट विफल: { $why }
map-failed-tag = [ मैप नहीं ]
map-failed = मैप उपलब्ध नहीं है
map-failed-body = यह लोड नहीं हो सका: { $why }।
map-title = मैप
map-none = इस गेम के लिए कोई इंटरैक्टिव मैप नहीं है
map-link = मैप लिंक करें
map-unlink = मैप अनलिंक करें
map-own-name = मैप { $number }
map-own-add = अपना मैप जोड़ें
map-own-about = आपके अपने पिन के लिए एक खाली ग्रिड। यह गेम में वहीं से शुरू होता है जहाँ आप खड़े हैं।
map-own-create = मैप जोड़ें
map-own-edit = नाम बदलने या हटाने के लिए राइट-क्लिक करें
map-own-rename = मैप का नाम
map-own-save = सेव करें
map-own-delete = मैप हटाएँ…
map-own-delete-title = मैप हटाएँ
map-own-delete-ask = { $name } और उसके सभी पिन हटाएँ?
map-own-waits = मैप वहीं से शुरू होता है जहाँ आप खड़े हैं: Impulse चालू रखते हुए गेम में जाएँ
map-tie = मुझे इस मैप पर दिखाएँ
map-tie-start = गेम शुरू करें
map-tie-look = गेम में जाएँ और एक बार चारों ओर देखें
map-tie-put = जहाँ आप खड़े हैं, मुझे वहाँ ड्रैग करें
map-tie-told = सटीक नहीं? नंबर ड्रैग करें। फिर दूर चलें
map-tie-walk = वहाँ से दूर चलें
map-tie-walked = { $far } में से { $n } मीटर
map-tie-next = काफ़ी दूर। अब जहाँ खड़े हैं, मुझे वहाँ ड्रैग करें
map-tie-check = यह आप हैं। गलत जगह? मार्कर ड्रैग करें
map-tie-loose = एक जगह गलत है। उसका नंबर वहाँ ड्रैग करें जहाँ आप खड़े थे
map-tie-mend = मेरी जगह ठीक करें
map-untie = मुझे इस मैप पर दिखाना बंद करें
map-here = मैं यहाँ हूँ
map-here-hint = आप इस पिन पर खड़े हैं: ऐसी दो-तीन जगहें बताते ही मैप आपको दिखाने लगेगा
map-link-title = मैप लिंक करें
map-link-caption = इनमें से कौन-सा टाइटल यह गेम है?
map-link-empty = किसी भी मैप सोर्स में इस नाम का टाइटल नहीं है।
map-refresh = रिफ़्रेश करें
map-tour = मैप टूर
map-data = डेटा
map-download-media = पिन मीडिया डाउनलोड करें…
map-download-title = पिन मीडिया
map-download-region = यह क्षेत्र डाउनलोड करें…
map-download-whole = पूरा मैप
map-download-pictures = प्रीव्यू और मूल फ़ोटो
map-download-videos = वीडियो
map-download-cached = कैश में
map-download-missing = { $count } उपलब्ध नहीं
map-download-budget = उपलब्ध
map-download-estimate = अनुमानित आकार
map-download-unknown = अज्ञात
map-download-rate = गति
map-download-eta = बाकी समय
map-download-parallel = एक साथ डाउनलोड
map-download-volume = { $size } / ~{ $total }
map-download-speed = { $size }/s
map-download-seconds = ~{ $n } सेकंड
map-download-minutes = ~{ $n } मिनट
map-download-hours = ~{ $n } घंटे
map-download-empty = डाउनलोड करने के लिए कोई पिन मीडिया नहीं बचा
map-download-progress = फ़ाइलें: { $done } / { $total }
map-download-percent = { $percent }%
map-download-failed = डाउनलोड विफल: { $count }
map-download-full = डाउनलोड सीमा पूरी हो गई। फिर से शुरू करने से पहले कैश में जगह जाँचें।
map-download-hint = मैप खुला रखें। आप इसे बाद में फिर से शुरू कर सकते हैं।
map-import-from = { $source } से इम्पोर्ट करें
map-loading-tag = [ लोड हो रहा है ]
map-loading = मैप लोड हो रहा है
map-loading-body = पहली बार लोड होने के बाद पिन और टाइल डिस्क पर सेव रहते हैं।
map-search = जगह, समूह या शब्द खोजें
map-search-in = यहाँ खोजें
map-search-key = Ctrl F
map-search-clear = खोज साफ़ करें
map-unfinished = मैप अभी बन रहा है: कुछ पिन गायब हो सकते हैं या जगह बदल सकते हैं।
map-view = व्यू
map-view-everything = सब कुछ
map-view-nothing = कुछ नहीं
map-view-custom = कस्टम
map-view-count = { $view } ({ $count })
map-my-views = मेरे व्यू
map-view-save-current = मौजूदा व्यू के रूप में सेव करें…
map-view-rename = नाम बदलें
map-view-delete = हटाएँ
map-view-changed = आपने यह व्यू बदल दिया है
map-view-reset = रीसेट करें
map-view-update = अपडेट करें
map-view-save-new = नए के रूप में सेव करें…
map-view-show-only = केवल यही दिखाएँ
map-view-show-all = सब कुछ दिखाएँ
map-view-save = व्यू सेव करें
map-view-rename-title = व्यू का नाम बदलें
map-view-name = नाम
map-view-cancel = रद्द करें
map-view-keeps = इसमें क्या सेव रहेगा
map-view-groups = मैप पर समूह
map-view-found = मिले हुए का फ़िल्टर
map-view-all = सभी
map-view-none = कोई नहीं
map-view-some = { $names } ({ $all } में से { $shown })
map-view-kept = हर मैप के लिए अलग, इसी कंप्यूटर पर सेव रहता है।
map-found = मिल गया
map-found-count = मिले
map-found-in = मिले · { $group }
map-found-percent = · { $percent }%
map-mark-found = मिला हुआ चिह्नित करें
map-mark-all-found = सभी को मिला हुआ चिह्नित करें
map-clear-found = मिले हुए हटाएँ
map-bulk-mark = { $name } को मिला हुआ चिह्नित करें?
map-bulk-clear = { $name } से मिले हुए के निशान हटाएँ?
map-results-groups = समूह
map-results-list = जगहें
map-manage-groups = छिपे और खाली समूह दिखाएँ
map-results-only = केवल मेल खाने वाले समूह दिखाएँ
map-unfound = नहीं मिला
map-back = सभी समूहों पर वापस
map-on-map = मैप पर
map-teleport = टेलीपोर्ट
map-teleportable-only = केवल टेलीपोर्ट योग्य
map-teleport-here = यहाँ टेलीपोर्ट करें
map-autofind = अपने-आप मिला चिह्नित करें
map-autofind-help = ऊँचाई भी गिनी जाती है। बिना ज्ञात ऊँचाई वाले पिन के पास 2 सेकंड रुकें। आपके अपने पिन खुद चिह्नित करें
map-autofind-within = दूरी
map-teleport-height = टेलीपोर्ट ऊँचाई
map-teleport-height-hint = मैप के पिन और बिंदुओं पर टेलीपोर्ट करते समय गेम की इकाइयों में जोड़ी जाने वाली ऊँचाई
map-pin-here = यहाँ पिन करें
map-pin-shot = स्क्रीनशॉट के साथ यहाँ पिन करें
map-pin-there = जहाँ देखें वहाँ पिन करें
map-pin-put = पिन वहाँ लगाएँ
map-confirm-teleport = टेलीपोर्ट की पुष्टि करें
map-delete-pin = पिन हटाएँ
map-delete-pin-hint = इसे मेरे पिन से हटाता है
map-confirm-delete = हटाने की पुष्टि करें
map-confirm-delete-hint = हमेशा के लिए हटाने के लिए फिर से दबाएँ
map-add-pin = यहाँ मेरा पिन जोड़ें
map-my-pin = मेरा पिन
map-my-pins = मेरे पिन
# Optional selector: $count
map-pin-name = मेरा पिन { $number }
map-name-field = इस पिन को नाम दें
map-note-field = कोई नोट
map-no-pins = जोड़ने के लिए मैप पर राइट क्लिक करें।
map-group = समूह
map-group-none = कोई समूह नहीं
map-group-pick = समूह चुनें
map-group-search = समूह खोजें
map-built-in = बिल्ट-इन
map-my-map = मेरा मैप
map-mine = मेरा
map-group-new-in = { $category } में नया समूह…
map-category-new = नई कैटेगरी…
map-group-new = नया समूह
map-group-name = नाम
map-group-category = कैटेगरी
map-category-name = नई कैटेगरी का नाम
map-group-color = रंग
map-group-color-follows = कैटेगरी वाला
map-group-cancel = रद्द करें
map-group-save = समूह सेव करें
map-icon = आइकन
map-icon-pick = आइकन चुनें
map-icon-search = आइकन खोजें
map-icon-default = डिफ़ॉल्ट
map-icon-upload = अपलोड करें…
map-my-icons = मेरे आइकन
map-my-icon = मेरा आइकन
map-regions = क्षेत्र
map-layer-regions = क्षेत्र
# Optional selector: $count
map-places = { $count ->
    [1] { $places } जगह
   *[other] { $places } जगहें
}
map-no-matches = कुछ मेल नहीं खाया। कोई समूह या छोटा शब्द आज़माएँ।
map-empty-view = इस व्यू से कोई जगह मेल नहीं खाती।
map-show-more = { $count } और दिखाएँ
map-nearby = आस-पास
map-copy = कॉपी करें
map-copied = कॉपी हो गया
map-hide-group = मैप पर सभी { $group } छिपाएँ
map-hide-group-hint = 'समूह' में आँख के आइकन से छिपे समूह दिखाएँ
map-this-pin = यह पिन
map-pin-hide = यह पिन छिपाएँ
map-pin-hide-hint = मैप और गिनती से बाहर
map-pin-unhide = यह पिन दिखाएँ
map-pin-unhide-hint = मैप और गिनती में वापस
map-pin-copy = अपनी कॉपी बनाएँ
map-pin-copy-hint = असली पिन छिपाता है और आपकी कॉपी उसके समूह में रखता है
map-add-media = मीडिया जोड़ें
map-media-remove = हटाएँ
map-hidden-pins = छिपे हुए पिन
map-pin-drag = Alt + ड्रैग से इसे खिसकाएँ
map-video = वीडियो
map-video-no-av1 = AV1 वीडियो चलाने के लिए Windows को एक मुफ़्त एक्सटेंशन चाहिए
map-video-get-av1 = AV1 Video Extension पाएँ
map-photo = फ़ोटो
map-layer-labels = जगहों के नाम
map-layer-clusters = पास के पिन समूहित करें
map-layer-mini-clusters = मिनीमैप पर भी
map-layer-rises = आस-पास की ऊँचाइयाँ
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = मैप खोलें
map-sidebar = साइडबार खोलें/बंद करें
map-media = मीडिया
map-follow = प्लेयर को फ़ॉलो करें
map-zoom-in = ज़ूम इन
map-zoom-out = ज़ूम आउट
map-layers = लेयर
map-style = मैप स्टाइल
map-show-on-map = मैप पर दिखाएँ
map-player = प्लेयर
map-player-accent = थीम एक्सेंट
map-player-size = आकार
map-player-small = छोटा
map-player-medium = मध्यम
map-player-large = बड़ा
map-player-shape = आकृति
map-player-crosshair = क्रॉसहेयर
map-player-arrow = तीर
map-player-dot = बिंदु
map-player-cone = दिशा कोन
map-player-cone-off = बंद
map-player-cone-short = छोटा
map-player-cone-long = लंबा
map-more = और
map-keys-game = गेम सामने होने पर
map-pin-off = जहाँ आप खड़े हैं वहाँ पिन करने के लिए गेम शुरू करें
map-follow-off = फ़ॉलो करने के लिए गेम शुरू करें
map-teleport-off = टेलीपोर्ट करने के लिए गेम शुरू करें
map-teleport-no-height = ट्रेनर से अभी ऊँचाई की जानकारी नहीं मिली है
map-this-spot = यह जगह
map-pin-name-new = मेरा पिन { $number }
map-teleported = टेलीपोर्ट हो गया
map-pin-deleted = पिन हटाया गया
map-imported = इम्पोर्ट हो गया
map-import-counts = मिले { $found } · नए पिन { $added } · अपडेट { $updated }
map-import-failed = इम्पोर्ट नहीं हुआ: { $why }
map-pack-export = पैक एक्सपोर्ट करें…
map-pack-import = पैक इम्पोर्ट करें…
map-pack-export-title = पैक एक्सपोर्ट करें
map-pack-import-title = पैक इम्पोर्ट करें
map-pack-name = नाम
map-pack-author = निर्माता
map-pack-description = विवरण
map-pack-holds = इसमें क्या शामिल है
map-pack-counts = पिन { $pins } · समूह { $groups } · कैटेगरी { $categories } · छिपे { $hidden }
map-pack-size = आकार लगभग { $size }
map-pack-with-progress = मेरी प्रगति के साथ
map-pack-with-views = मेरे व्यू के साथ ({ $count })
map-pack-views = व्यू { $count }
map-pack-take-progress = इसकी प्रगति के साथ (मिले हुए केवल जुड़ेंगे)
map-pack-save = एक्सपोर्ट करें…
map-pack-take = इम्पोर्ट करें
map-pack-restore = रीस्टोर करें
map-pack-cancel = रद्द करें
map-pack-pick = पैक चुनें
map-pack-file = मैप पैक
map-pack-saved = पैक एक्सपोर्ट हो गया
map-pack-not-saved = एक्सपोर्ट नहीं हुआ: { $why }
map-pack-taken = पैक इम्पोर्ट हो गया
map-pack-restored = मेरा मैप रीस्टोर हो गया
map-pack-unreadable = यह पैक नहीं है, या फ़ाइल खराब है
map-pack-by = { $author } द्वारा · रिवीज़न { $revision }
map-pack-revision = रिवीज़न { $revision }
map-pack-elsewhere = यह पैक { $map } के लिए है: इसे इम्पोर्ट करने के लिए वह मैप खोलें।
map-pack-own = आपका अपना मैप: मेरा मैप इसी वर्शन पर लौट जाएगा।
map-pack-newer = आपके पास मौजूद पैक को अपडेट करेगा (रिवीज़न { $revision })।
map-pack-older = आपके पास मौजूद पैक से पुराना है (रिवीज़न { $revision })।
map-pack-same = आपके पास यह रिवीज़न पहले से है।
map-pack-remove = पैक हटाएँ
map-pack-remove-again = हटाने के लिए फिर से दबाएँ
map-pack-not-removed = हटाया नहीं जा सका: { $why }
map-pack-pin-copy-hint = इसे आप बदल सकते हैं; असली वाला अपने पैक में ही रहेगा
map-pin-show-anyway = फिर भी दिखाएँ
map-pin-show-anyway-hint = मैप पर वापस दिखेगा, भले ही कोई पैक इसे छिपाता हो
map-pin-hidden-by = छिपाया गया: { $who }
map-hidden-by-you = आप
map-actions = कार्रवाइयाँ
map-group-new-here = यहाँ नया समूह…
map-show-all = सभी दिखाएँ
map-hide-all = सभी छिपाएँ
map-group-show = मैप पर दिखाएँ
map-group-hide = मैप पर छिपाएँ
map-mark-unfound = नहीं मिला चिह्नित करें
map-group-edit = समूह एडिट करें…
map-group-edit-title = समूह एडिट करें
map-group-delete = समूह हटाएँ…
map-group-delete-title = समूह हटाएँ
map-group-delete-ask = { $name } हटाएँ? इसके पिन मेरे पिन में बने रहेंगे।
map-category-edit = कैटेगरी एडिट करें…
map-category-new-title = नई कैटेगरी
map-category-edit-title = कैटेगरी एडिट करें
map-category-save = कैटेगरी सेव करें
map-category-delete = कैटेगरी हटाएँ…
map-category-delete-title = कैटेगरी हटाएँ
map-category-delete-ask = { $name } और इसके समूह हटाएँ? इनके पिन मेरे पिन में बने रहेंगे।
map-pin-delete = पिन हटाएँ…
map-pin-delete-ask = { $name } को हमेशा के लिए हटाएँ?
map-delete = हटाएँ
map-pack-turn-on = चालू करें
map-pack-turn-off = बंद करें
map-pack-remove-menu = पैक हटाएँ…
map-pack-remove-ask = { $name } हटाएँ? इसके पिन पर आपके मिले हुए के निशान बने रहेंगे।
map-pack-remove-yes = हटाएँ
map-fold-all = सभी समेटें
map-unfold-all = सभी खोलें
map-new = नया
map-list-which = कौन-से पिन
map-list-all = सभी
map-list-from-packs = पैक से
map-pack-details = विवरण…
map-pack-compare = मैप पर तुलना करें
map-compare-original = मूल मैप
map-compare-with-packs = पैक के साथ
map-pack-changes = यह पैक क्या बदलता है
map-pack-added = जोड़े गए
map-pack-hidden = छिपाए गए
map-pack-replaced = अपनी कॉपियों से बदले गए
map-pack-files = फ़ाइलें
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] { $groups } समूह
   *[other] { $groups } समूह
} · { $pins ->
    [one] { $pins } पिन
   *[other] { $pins } पिन
}
map-pack-pins = { $count ->
    [one] { $count } पिन
   *[other] { $count } पिन
}
map-pack-files-count = { $icons ->
    [one] { $icons } आइकन
   *[other] { $icons } आइकन
} · { $media ->
    [1] 1 मीडिया फ़ाइल
    [one] { $media } मीडिया फ़ाइलें
   *[other] { $media } मीडिया फ़ाइलें
}
map-with-key = { $name } ({ $key })
map-keys-map = मैप में
map-find = खोजें
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = मीडिया बदलें
map-media-turn-key = Shift ← →
map-turn = मैप घुमाएँ
map-turn-key = Q E · Ctrl या व्हील ड्रैग
map-north = उत्तर ऊपर
map-north-key = N
map-route-track = ट्रैक
map-route-track-key = R
map-route-stop-tracking = ट्रैकिंग बंद करें
map-route-next = अगला जो नहीं मिला
map-route-nearest = सबसे पास का जो नहीं मिला, ट्रैक करें
map-sort = क्रम
map-sort-default = डिफ़ॉल्ट
map-sort-nearest = सबसे पास
map-route-stop = रोकें
map-route-off = ट्रैक करने के लिए गेम शुरू करें।
map-route-waiting = आपकी लोकेशन का इंतज़ार है
map-side-n = उ
map-side-ne = उपू
map-side-e = पू
map-side-se = दपू
map-side-s = द
map-side-sw = दप
map-side-w = प
map-side-nw = उप

## Overlay

overlay-dock-mods = मॉड
overlay-dock-map = मैप
overlay-dock-session = सेशन
overlay-dock-minimap = मिनीमैप
overlay-dock-nearby = आस-पास
overlay-dock-toasts = नोटिफ़िकेशन
# overlay-dock-hide = { $dock }: hide
overlay-dock-full = फ़ुलस्क्रीन
overlay-dock-restore = फ़ुलस्क्रीन बंद करें
overlay-nearby-sample-name = सैंपल पिन
overlay-nearby-sample-group = इसका समूह
overlay-nearby-sample-note = पिन का विवरण यहाँ दिखेगा, ज़्यादा से ज़्यादा दो पंक्तियों में।
overlay-nearby-picture = तस्वीर दिखाएँ
overlay-nearby-description = विवरण दिखाएँ
overlay-nearby-hotkey = हॉटकी दिखाएँ
overlay-nearby-hide-after = पॉपअप छिपने का समय
overlay-nearby-never = कभी नहीं
overlay-nearby-seconds = { $n } सेकंड
overlay-nearby-radius = दायरा
overlay-nearby-metres = ~{ $n } मीटर
overlay-minimap-tag = [ मिनीमैप ]
overlay-no-live-map = कोई लाइव मैप नहीं
overlay-no-live-map-hint = यह तब आपको फ़ॉलो करता है जब मैप वाले किसी गेम में लोकेशन दिखाने वाला ट्रेनर चल रहा हो।
overlay-ready = ओवरले तैयार है
overlay-ready-open = खोलने के लिए दबाएँ
overlay-pin-saved = पिन सेव हो गया
overlay-mod-changed = मॉड बदला
world-focus = निशाने पर पिन
# outdated, English now: Moving a pin
world-editing = पिन खिसकाना - सिंगल कुंजियाँ
world-found = मिला चिह्नित करें
world-unfound = नहीं मिला
world-track = ट्रैक
world-edit = खिसकाएँ
world-left = बाएँ
world-right = दाएँ
world-up = ऊपर
world-down = नीचे
world-far = और दूर
world-near = और पास
world-fast = तेज़
world-save = सेव करें
world-confirm = हटाने के लिए फिर दबाएँ
world-deleted = पिन हटाया गया
world-retry = मैप तैयार नहीं है। फिर कोशिश करें
world-found-help = निशाने वाले पिन को मिला हुआ चिह्नित करता है, दोबारा दबाने पर हटाता है
world-track-help = निशाने वाले पिन को ट्रैक करता है, दोबारा दबाने पर रोकता है
world-travel-help = आपको निशाने वाले पिन पर ले जाता है
world-edit-help = मैप खोले बिना आपके अपने पिन को खिसकाता है
world-on-map-help = निशाने वाले पिन पर ओवरले का मैप खोलता है
world-side-help = 10 सेमी
world-height-help = 10 सेमी
world-depth-help = ज़मीन के साथ 10 सेमी
world-fast-help = 1 मीटर खिसकाने के लिए दबाए रखें
world-save-help = नई जगह सेव करता है
world-cancel-help = पिन को वहीं छोड़ देता है जहाँ वह था
world-delete-help = दो बार दबाएँ
world-sidebar-key = Ctrl P
world-off = मैप के पिन सीधे गेम में ही दिखते हैं, हर पिन अपने नाम और दूरी के साथ।
world-turn-on = चालू करें
world-show = पिन दिखाएँ
world-show-help = गेम में पिन दिखाता या छिपाता है
world-style = दिखावट
world-style-round = गोल
world-style-flag = झंडा
world-style-icon = आइकन
world-style-diamond = डायमंड
world-solid = 3D
world-solid-medal = मेडल
world-solid-beacon = बीकन
world-solid-chevrons = शेवरॉन
world-size = आकार
world-dynamic = दूरी के साथ छोटे
world-grouping = पिन समूहित करें
world-walls = दीवारों के पीछे
world-walls-help = पिन कितना दिखता है। 100% पर धुँधलापन बंद हो जाता है
world-menus = मेनू में छिपाएँ
world-density = सघनता
world-few = कम
world-normal = सामान्य
world-everything = सब कुछ
world-shortcuts = पिन पर कुंजियाँ
world-game = यह गेम
world-distant = दूर
world-medium = मध्यम
world-tracked = ट्रैक किया गया
world-camp = कैंप
world-look = गेम में देखें
world-look-back = ओवरले पर वापस
world-names = लेबल
world-names-sights = निशाने पर
world-names-near = पास के
world-names-all = सभी
world-brief = केवल दूरी
world-keys-bar = बार
world-keys-wheel = व्हील
world-wheel = पिन व्हील
world-wheel-help = किसी पिन पर दबाए रखें, कार्रवाई की ओर ले जाएँ, फिर छोड़ दें
world-hold = केवल CTRL+SHIFT दबाए रखने पर
world-moving = { $name } खिसका रहे हैं
world-moved = { $along } मीटर आगे, { $up } मीटर ऊपर
world-names-help = 'पास के' मतलब 20 मीटर के भीतर
world-level-help = ये आपकी ही ऊँचाई पर दिखते हैं
world-aim-help = अगर आपका कैरेक्टर केंद्र को ढकता है
world-behind-help = ऑटो इसे तब सीखता है जब आप खड़े रहकर चारों ओर देखते हैं। अगर आपका तीर गलत जगह हो तो इसे सेट करें
overlay-world = दुनिया में पिन
overlay-world-radius = दायरा
overlay-world-most = एक साथ पिन
overlay-world-heightless = बिना ऊँचाई वाले पिन
overlay-world-aim = केंद्र से ऊपर देखें
overlay-world-behind = आपके पीछे कैमरा
overlay-world-behind-auto = ऑटो
overlay-world-behind-told = कैमरा आपसे { $n } मीटर पीछे
overlay-world-find = फिर से खोजें
overlay-world-needs = कैमरा: ट्रेनर या आपकी लोकेशन दिखाने वाला मैप चाहिए
overlay-world-waits = कैमरा: गेम की प्रतीक्षा में
overlay-world-looks = कैमरा: खोजा जा रहा है
overlay-world-sees = कैमरा: मिल गया
overlay-world-unfound = कैमरा नहीं मिला
overlay-world-off = दुनिया में पिन बंद हैं
overlay-world-unfound-help = { $key } → मैप → दुनिया में पिन
overlay-world-turn = कुछ सेकंड के लिए चारों ओर देखें
overlay-world-found = कैमरा मिल गया
overlay-world-tie = दिखाएँ कि आप कहाँ खड़े हैं
overlay-tie-far = काफ़ी दूर
overlay-world-aiming = { $key } से रद्द
overlay-world-nowhere = वहाँ पिन करने के लिए कुछ नहीं है
overlay-world-inside = इन-गेम ओवरले मोड चाहिए
overlay-world-no-depth = इस गेम में काम नहीं करता
overlay-mod-refused = लागू नहीं हुआ
overlay-collection-on = { $count ->
    [one] { $count } मॉड चालू
   *[other] { $count } मॉड चालू
}
overlay-toasts-show-for = दिखाने का समय
overlay-toasts-sample-map = सैंपल मैप
overlay-toasts-sample-mod = सैंपल मॉड
overlay-mods-numbers = क्रमांक दिखाएँ
overlay-mods-hotkeys = हॉटकी दिखाएँ
overlay-mode = मोड
overlay-mode-hint = इन-गेम: जहाँ संभव हो गेम की तस्वीर के अंदर; गेम पर फ़ोकस बना रहता है
overlay-mode-over = गेम के ऊपर
overlay-mode-in-game = इन-गेम
overlay-dll = इन-गेम ओवरले
overlay-dll-downloading = डाउनलोड हो रहा है...
overlay-dll-missing = पहली बार गेम को ज़रूरत पड़ने पर डाउनलोड होता है
overlay-dll-failed = डाउनलोड नहीं हुआ, { $why }
overlay-dll-downloaded = ओवरले डाउनलोड हुआ
overlay-dll-updated = ओवरले अपडेट हुआ
overlay-dll-note = एंटीवायरस पूछ सकता है
overlay-unavailable = इन-गेम ओवरले उपलब्ध नहीं है
overlay-unavailable-body = लगता है Proton के तहत इस गेम के लिए इन-गेम ओवरले उपलब्ध नहीं है। इसके बजाय रिमोट पैनल इस्तेमाल करें: अपने फ़ोन पर, या Steam ओवरले के ब्राउज़र (Shift+Tab) में।
overlay-other-gpu = Impulse और गेम अलग-अलग GPU पर चल रहे हैं। इन-गेम इस्तेमाल करने के लिए, Windows की ग्राफ़िक्स सेटिंग में Impulse के लिए गेम वाला GPU चुनें।
overlay-unavailable-off = इस गेम के लिए ओवरले बंद करें
overlay-unavailable-ok = ठीक है
overlay-hotkey = हॉटकी
# outdated, English now: keyboard or mouse, only while the game is in front
overlay-hotkey-hint = मॉडिफ़ायर और एक खाली कुंजी; केवल तब जब गेम सामने हो
overlay-minimap-hotkey = मिनीमैप हॉटकी
overlay-minimap-hotkey-hint = मिनीमैप दिखाता या छिपाता है
overlay-zoom-in-hotkey = मिनीमैप ज़ूम इन
overlay-zoom-in-hotkey-hint = मिनीमैप को ज़ूम इन करता है
overlay-zoom-out-hotkey = मिनीमैप ज़ूम आउट
overlay-zoom-out-hotkey-hint = मिनीमैप को ज़ूम आउट करता है
overlay-mark-nearby-hotkey = आस-पास पिन मिला चिह्नित करें
overlay-mark-nearby-hotkey-hint = आस-पास वाले पिन को मिला हुआ चिह्नित करता है
overlay-show-nearby-hotkey = आस-पास पिन मैप पर दिखाएँ
overlay-show-nearby-hotkey-hint = आस-पास वाले पिन पर ओवरले का मैप खोलता है
overlay-teleport-nearby-hotkey = आस-पास पिन पर टेलीपोर्ट करें
overlay-teleport-nearby-hotkey-hint = ट्रेनर सक्षम होने पर आपको आस-पास वाले पिन पर ले जाता है
overlay-teleport-back-hotkey = वापस टेलीपोर्ट करें
overlay-teleport-back-hotkey-hint = पिछले टेलीपोर्ट से पहले आप जहाँ थे वहाँ वापस ले जाता है
overlay-track-next-hotkey = अगला जो नहीं मिला, ट्रैक करें
overlay-track-next-hotkey-hint = सबसे पास जो नहीं मिला उसे ट्रैक करता है, और हर बार दबाने पर अगले को
overlay-dock-tracking = ट्रैकिंग
overlay-tracking-sample = किसी पिन को यहाँ फ़ॉलो करने के लिए उस पर ट्रैक दबाएँ
overlay-teleported-back = जहाँ आप थे
overlay-back = वापस
overlay-settings = ओवरले सेटिंग
overlay-heading-up = मिनीमैप आपके साथ घूमे
overlay-minimap-nearby = आस-पास वाला पिन हाइलाइट करें
overlay-exclusive-title = एक्सक्लूसिव फ़ुलस्क्रीन
overlay-exclusive-body = यह गेम एक्सक्लूसिव फ़ुलस्क्रीन में चल रहा है, जहाँ हो सकता है ओवरले न दिखे और गेम मिनिमाइज़ हो जाए। बेहतर अनुभव के लिए, गेम की वीडियो सेटिंग में इसे बॉर्डरलेस विंडोड पर बदलें।
overlay-exclusive-chip = एक्सक्लूसिव फ़ुलस्क्रीन: गेम को बॉर्डरलेस पर बदलें
overlay-exclusive-skip = दोबारा न दिखाएँ
overlay-exclusive-ok = ठीक है
overlay-exclusive-ask-hint = एक्सक्लूसिव फ़ुलस्क्रीन पर खोलने से पहले पूछें

## Settings

settings = सेटिंग
settings-find = सेटिंग खोजें
settings-find-none = कोई सेटिंग मेल नहीं खाती
settings-appearance = दिखावट
settings-sources = सोर्स
settings-overlay = ओवरले
settings-hotkeys = हॉटकी
settings-app = ऐप
settings-resources = संसाधन
settings-sync = सिंक
settings-plugins = प्लगइन
settings-about = जानकारी
sources-account = अकाउंट
sources-signed-in = साइन इन है
sources-signed-out = साइन इन नहीं है
sources-signed-out-hint = ट्रेनर और मैप के लिए यह ज़रूरी है।
sources-signing-in = साइन इन हो रहा है...
sources-sign-out = साइन आउट करें
sources-sign-out-failed = साइन आउट नहीं हुआ, { $why }
sources-off-kept = बंद होने पर इसके ट्रेनर हर गेम से हट जाते हैं। इनसे आपने जो बनाया है, वह सुरक्षित रहता है।
sources-last-on = एक इंजन चालू रहता है
sources-held = पहले सेशन रोकें
accent = एक्सेंट
accent-hint = चुने हुए विकल्प और सक्रिय कंट्रोल को हाइलाइट करता है
sidebar = साइडबार
sidebar-hint = गेम की पंक्ति का शुरुआती आइटम
sidebar-number = संख्या
sidebar-thumbnail = थंबनेल
badges = बैज
badges-hint = दो इंजन चालू होने पर गेम के ट्रेनर
badges-text = टेक्स्ट
badges-dots = बिंदु
badges-hidden = छिपे हुए
panels = पैनल
panels-hint = मैप और सेशन मॉड के ऊपर, या उनके बगल में
panels-top = ऊपर
panels-side = बगल में
banner = गेम बैनर
banner-hint = टाइटल के पीछे गेम की तस्वीर
language = भाषा
language-hint = Impulse के खुद के टेक्स्ट की भाषा
language-system = सिस्टम
language-option = { $name } ({ $percent }%)
language-override = ओवरराइड
language-folder = फ़ोल्डर खोलें
language-folder-tip = अनुवाद फ़ाइलों के लिए locales फ़ोल्डर खोलें
language-export = एक्सपोर्ट करें
language-export-tip = इस भाषा में जो अनुवाद कम हैं उनके लिए फ़ाइल लिखें, बिना पुराना मिटाए
language-reload = रीलोड करें
language-reload-tip = डिस्क से अनुवाद फ़ाइलें दोबारा लोड करें
close-to-tray = ट्रे में बंद करें
close-to-tray-hint = बंद करने का बटन Impulse को छिपा देता है; ट्रे आइकन से बाहर निकलें
hide-from-capture = कैप्चर से छिपाएँ
hide-from-capture-hint = स्क्रीनशॉट, रिकॉर्डिंग और स्ट्रीम में Impulse विंडो नहीं दिखेगी
hide-from-capture-inside = केवल विंडो को छिपाता है: इन-गेम ओवरले फिर भी कैप्चर होता है
proxy = प्रॉक्सी
proxy-hint = डाउनलोड, अपडेट और Drive के लिए; खाली छोड़ने पर सिस्टम की सेटिंग लागू होती है
proxy-placeholder = host:port
proxy-refused = यह प्रॉक्सी पता नहीं है: पिछला वाला ही इस्तेमाल में रहेगा
folder-path = फ़ोल्डर का पथ
folder-select = फ़ोल्डर चुनें
folder-choices = मिले हुए फ़ोल्डर
settings-sounds = आवाज़ें
sounds-toggle-on = चालू होने पर
sounds-toggle-on-hint = मॉड चालू होने पर चढ़ती हुई धुन
sounds-toggle-off = बंद होने पर
sounds-toggle-off-hint = मॉड बंद होने पर उतरती हुई धुन
sounds-slider = स्लाइडर
sounds-slider-hint = हर चरण पर एक टिक; खींचते समय अक्सर बजती है
sounds-number = संख्याएँ
sounds-number-hint = वैल्यू बदलने पर एक टिक
sounds-button = बटन
sounds-button-hint = बटन मॉड लागू होने पर एक क्लिक
sounds-selection = विकल्प
sounds-selection-hint = दूसरा विकल्प चुनने पर एक धुन
sounds-rejected = मॉड लागू नहीं हुआ
sounds-rejected-hint = ट्रेनर द्वारा बदलाव ठुकराने पर एक धुन
sounds-listen = सुनें
sounds-choose = इसके बजाय चलाने के लिए कोई WAV फ़ाइल चुनें
sounds-reset = पहले वाली बिल्ट-इन आवाज़ पर लौटें
sounds-refused = WAV फ़ाइल नहीं है, या 1 MB से बड़ी है
sounds-prompt = WAV फ़ाइल चुनें

## Look

look-preset = प्रीसेट
look-preset-hint = कोई लुक लोड या सेव करें
look-preset-default = डिफ़ॉल्ट
look-preset-hud = Acid HUD
look-preset-web = वेब
look-preset-winter = नया साल
look-name = नाम
look-save = सेव करें
look-rename = नाम बदलें
look-delete = हटाएँ
look-refused-name = इसे कोई नाम दें
look-refused-full = बहुत सारे लुक सेव हैं: कोई एक हटाएँ
look-refused-big = सेव करने के लिए बहुत बड़ा है
look-accent-auto = ऑटो
look-mode = मोड
look-mode-hint = डार्क या लाइट
look-mode-dark = डार्क
look-mode-light = लाइट
look-style = स्टाइल
look-style-hint = सॉफ़्ट, या HUD के बड़े अक्षर और फ़्रेम
look-style-soft = सॉफ़्ट
look-style-hud = HUD
look-surface = सतह
look-surface-hint = पेज के ऊपर पैनल कैसे दिखते हैं
look-surface-flat = सपाट
look-surface-subtle = हल्की उभरी
look-surface-glass = काँच जैसी
look-stage = बैकग्राउंड
look-stage-hint = सब कुछ के पीछे क्या दिखता है
look-stage-plain = सादा
look-stage-clean = साफ़
look-stage-noisy = दानेदार
look-stage-grid = ग्रिड
look-stage-image = इमेज
look-stage-video = वीडियो
look-stage-snow = बर्फ़
look-media = फ़ाइल
look-media-none = कोई फ़ाइल नहीं
look-media-choose = फ़ाइल चुनें
look-blur = धुँधलापन
look-blur-hint = तस्वीर के ऊपर, px में
look-fps = अधिकतम fps
look-fps-hint = वीडियो एक सेकंड में जितने फ़्रेम दिखाता है
look-dim = डिम
look-dim-hint = पेज का कितना रंग इसे ढकता है
look-density = सघनता
look-density-hint = कोई कंट्रोल कितनी जगह लेता है
look-density-compact = कॉम्पैक्ट
look-density-comfortable = आरामदायक
look-density-spacious = खुला-खुला
look-motion = मोशन
look-motion-hint = इंटरफ़ेस का कितना हिस्सा हिलता-डुलता है
look-motion-none = कुछ नहीं
look-motion-reduced = कम
look-motion-full = पूरा
look-speed = स्क्रॉल गति
look-speed-hint = माउस व्हील कितना स्क्रॉल करे। 100% Windows में सेट गति है
look-smooth = स्मूद स्क्रॉलिंग
look-smooth-hint = पूरे मोशन में माउस व्हील का स्मूद स्क्रॉल (0 = बंद)
look-theme = थीम
look-layout = लेआउट
look-color = रंग
look-details = विवरण
look-advanced = एडवांस
look-lightness = एक्सेंट चमक
look-lightness-hint = चुना गया रंग कितना हल्का है
look-chroma = एक्सेंट चटखपन
look-chroma-hint = यह कितना गाढ़ा या चटख है
look-hue = एक्सेंट रंग
look-hue-hint = रंग चक्र पर इसकी जगह
look-contrast = कंट्रास्ट
look-contrast-hint = टेक्स्ट और किनारे कितने उभरकर दिखते हैं
look-ground = बेस सतह
look-ground-hint = पेज का हल्कापन
look-lift = उभार
look-lift-hint = पैनल पेज से कितने उभरे दिखते हैं
look-pop-lift = पॉपअप उभार
look-pop-lift-hint = मेनू और डायलॉग के लिए भी यही
look-tint = टिंट
look-tint-hint = ग्रे रंगों में एक्सेंट की झलक
look-veil = परत
look-veil-hint = पीछे की चीज़ों पर इसका खुद का रंग
look-frost = फ़्रॉस्ट
look-frost-hint = इसके पीछे का धुँधलापन, px में
look-pop-veil = पॉपअप परत
look-pop-veil-hint = मेनू और डायलॉग के लिए भी यही
look-pop-frost = पॉपअप फ़्रॉस्ट
look-pop-frost-hint = और उनका धुँधलापन
look-lens = लेंस
look-lens-hint = किनारा पीछे की चीज़ों को कितना मोड़ता है
look-radius = गोलाई
look-radius-hint = कोने कितने गोल हैं, px में
look-text = टेक्स्ट साइज़
look-text-hint = मुख्य टेक्स्ट, px में
look-nose = नोक
look-nose-hint = पॉपअप अपने लक्ष्य की ओर इशारा करता है
look-font = इंटरफ़ेस फ़ॉन्ट
look-mono = मोनो फ़ॉन्ट
look-font-default = डिफ़ॉल्ट
look-font-list = इंस्टॉल किए गए फ़ॉन्ट
look-colors = रंग
look-colors-hint = #RRGGBB, अपने-आप निकालने के लिए खाली छोड़ें
look-color-page = पेज
look-color-text = टेक्स्ट
look-color-success = सफलता
look-color-warning = चेतावनी
look-color-danger = खतरा
look-color-info = जानकारी
look-color-unset = अपने-आप तय
look-file = थीम फ़ाइल
look-file-hint = JSON के रूप में लुक
look-copy = JSON कॉपी करें
look-paste = JSON पेस्ट करें
look-reset = रीसेट करें

## Remote

remote = रिमोट पैनल
remote-open = रिमोट पैनल: फ़ोन से Impulse कंट्रोल करें
remote-switch = फ़ोन एक्सेस
remote-hint = इसी नेटवर्क के फ़ोन से Impulse कंट्रोल करें
remote-map-media = मैप फ़ोटो शेयर करें
remote-map-media-hint = पेयर किए गए डिवाइस को निजी और पैक पिन की फ़ोटो देखने दें
remote-address = पता
remote-address-hint = इसे फ़ोन से स्कैन करें; कोड एक बार पेयर होता है और हर 5 मिनट में बदलता है
remote-copy-link = पेयरिंग लिंक कॉपी करें
remote-failed = सुनने के लिए कोई नेटवर्क पता नहीं मिला
remote-network = नेटवर्क
remote-network-hint = जिस पर फ़ोन जुड़ा है
remote-network-auto = ऑटोमैटिक
remote-network-auto-on = ऑटोमैटिक ({ $network })
remote-network-adapter = { $adapter } · { $address }
remote-network-lost = अभी इस PC पर नहीं है
remote-network-lost-on = अभी इस PC पर नहीं है: { $network } पर चल रहा है
remote-devices = डिवाइस
remote-devices-hint = पेयर किए गए फ़ोन और ब्राउज़र; हटाया गया डिवाइस तुरंत साइन आउट हो जाता है
remote-no-devices = अभी कोई डिवाइस नहीं
remote-device = डिवाइस { $number }
# $client: the app or browser it paired through, by its own name (Chrome, Impulse).
remote-device-via = { $client } · डिवाइस { $number }
remote-unknown-device = ब्राउज़र
remote-revoke = हटाएँ
remote-trust = सादा HTTP: इस नेटवर्क पर कोई भी इसे देख सकता है। केवल भरोसेमंद नेटवर्क पर इस्तेमाल करें।
remote-blocked = Windows फ़ायरवॉल फ़ोन को ब्लॉक कर रहा है
remote-blocked-body = निजी नेटवर्क पर Impulse को अनुमति दें: Windows एडमिनिस्ट्रेटर अधिकार माँगेगा।
remote-allow = फ़ायरवॉल में अनुमति दें
remote-allowing = Windows का इंतज़ार हो रहा है
remote-allow-failed = फ़ायरवॉल नियम नहीं जोड़ा जा सका: लॉग देखें।
remote-public = यह नेटवर्क Public है
remote-public-body = Windows Public नेटवर्क पर फ़ोन को ब्लॉक करता है: अगर आपको इस पर भरोसा है तो इसे Private बनाएँ।
remote-network-settings = नेटवर्क सेटिंग
remote-app = Android के लिए Impulse
remote-app-body = कोड स्कैन करता है और स्क्रीन चालू रखता है
remote-app-get = ऐप पाएँ
remote-tips = अगर फ़ोन कनेक्ट न हो
remote-tip-network = फ़ोन इसी PC के नेटवर्क पर होना चाहिए: मोबाइल डेटा, गेस्ट Wi-Fi या VPN पर नहीं।
remote-tip-firewall = Windows फ़ायरवॉल बिना पूछे Impulse को ब्लॉक कर सकता है, खासकर Public नेटवर्क पर: इस नेटवर्क को Private बनाएँ, या Windows Security > Firewall & network protection > Allow an app through firewall में Impulse को अनुमति दें।
remote-tip-isolation = कुछ राउटर Wi-Fi डिवाइस को एक-दूसरे से अलग रखते हैं (AP या क्लाइंट आइसोलेशन): इसे बंद करें, या दूसरा नेटवर्क आज़माएँ।
remote-tip-tailscale = दोनों डिवाइस पर Tailscale चालू होने पर, नेटवर्क में उसका पता चुनें।
remote-note-changed = सूची बदल गई है: फिर कोशिश करें।
remote-note-not-live = पहले गेम शुरू करें।
remote-note-unsaved = मैप की सेटिंग बदल गई, लेकिन PC उसे सेव नहीं कर सका। फिर कोशिश करें।
remote-note-busy = कोई दूसरा गेम चल रहा है, या ट्रेनर अभी तैयार नहीं है।
remote-start-busy = कोई दूसरा सेशन चल रहा है।
remote-start-not-installed = इस PC पर इंस्टॉल नहीं है।
remote-start-no-trainer = ट्रेनर अभी लोड नहीं हुआ है।
remote-start-not-running = पहले PC पर गेम शुरू करें।
remote-run-ended = सेशन रुक गया: { $why }। गेम फिर से शुरू होने तक हो सकता है मॉड चालू रहें।

## Plugins

plugins-install = इंस्टॉल करें
plugins-install-hint = manifest.json वाला फ़ोल्डर या .zip; पहले आप इसके एक्सेस को मंज़ूरी देंगे
# outdated, English now: Choose a folder
plugins-folder = फ़ोल्डर
# outdated, English now: Choose a .zip
plugins-zip = ZIP
plugins-pick-folder = प्लगइन का फ़ोल्डर चुनें
plugins-pick-zip = प्लगइन की .zip फ़ाइल चुनें
# plugins-safe = Plugins are off for this start
# plugins-access = Permissions
# plugins-items = Contributions
# plugins-upgrade = Made for another version of Impulse
# plugins-upgrade-hint = Install it again to get one that works here. Your settings stay.
# outdated, English now: No plugins yet
plugins-none = कोई प्लगइन इंस्टॉल नहीं है
plugins-approve-title = { $name } { $version } इंस्टॉल करें?
plugins-replaces = वर्शन { $version } की जगह लेगा
plugins-hosts = डेटा मँगाता है
plugins-links = लिंक खोलता है
plugins-no-hosts = कुछ नहीं
plugins-new = नया
# outdated, English now: Check the requested access. A plugin can send data it reads to the listed hosts. Install only plugins you trust.
plugins-sandbox = यह एक सैंडबॉक्स में चलता है और केवल इन्हीं होस्ट से जुड़ता है। केवल उन्हीं प्लगइन को इंस्टॉल करें जिन पर आपको भरोसा हो।
plugins-approve = मंज़ूर करें
plugins-cancel = रद्द करें
plugins-version = वर्शन { $version }, { $size } जगह लेता है
plugins-remove = हटाएँ
# plugins-storage = Saved data: { $size }. Disable the plugin to clear its data.
# plugins-clear-storage = Clear
# plugins-first = Move to front
plugins-value = वैल्यू
# plugins-progress = Progress
# A part and the plugin that adds it: "Try counter, from Boss timers".
# plugins-from = { $part }, from { $plugin }
# The head over what plugins add to a menu or a search.
# plugins-group = From plugins
# plugins-part-menu = { $part }: what adds it, move, turn off
# The head over a plugin's name: this part is added by it.
# plugins-part-by = Added by
# plugins-part-late = It did not answer in time
# plugins-part-failed = It ran into an error
# plugins-part-at = At { $time }.
# plugins-part-at-own = At { $time }. Impulse's own card can stand in.
# plugins-part-old = These numbers are from { $time }
# plugins-part-old-late = The last try to refresh them ran past its time.
# plugins-part-old-failed = The last try to refresh them failed.
# plugins-part-refused = { $plugin } could not do that now
# plugins-try-again = Try again
# plugins-use-own = Use Impulse's own
# plugins-see-why = See why
# plugins-turn-off = Turn off
# plugins-move-up = Move { $name } up
# plugins-move-down = Move { $name } down

## Resources

media-pictures = तस्वीरें
media-pictures-hint = गेम आर्ट और पिन की तस्वीरें
media-tiles = मैप टाइल
media-tiles-hint = आपके खोले गए मैप की ज़मीन
media-videos = वीडियो
media-videos-hint = पिन क्लिप
resources-reading = आकार पढ़ा जा रहा है...
resources-in-use = इस्तेमाल में
resources-in-use-hint = वह सब कुछ जो Impulse इस PC पर रखता है
resources-clear = साफ़ करें
resources-on-restart = रीस्टार्ट पर
resources-clears-on-restart = रीस्टार्ट पर साफ़ होगा
resources-clear-caches = सभी कैश साफ़ करें
resources-clear-caches-hint = नीचे दिया गया आपका डेटा सुरक्षित रहेगा
resources-clear-all = सब साफ़ करें
resources-limit = मीडिया सीमा
resources-limit-hint = इसके पार होने पर सबसे लंबे समय से इस्तेमाल न हुआ मीडिया हट जाता है
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-10g = 10 GB
resources-limit-none = कोई सीमा नहीं
resources-kept = सुरक्षित रखा गया
resources-progress = मैप प्रगति
resources-progress-hint = मिले हुए पिन और आपके अपने पिन
resources-synced = सिंक है
resources-hotkeys = हॉटकी
resources-hotkeys-hint = आपके द्वारा सेट की गई कुंजियाँ
resources-logs = लॉग
resources-logs-hint = ज़्यादा से ज़्यादा दो फ़ाइलें, जिन्हें लॉग पढ़ता है
resources-reset = रीसेट करें
resources-reset-title = हॉटकी रीसेट करें
resources-reset-ask = आपकी सेट की गई हर कुंजी ट्रेनर की अपनी कुंजी पर लौट जाएगी।
resources-data-folder = डेटा फ़ोल्डर
resources-open = खोलें
resources-map-delete = हटाएँ
resources-map-shown = स्क्रीन पर
resources-delete-title = इस मैप का डेटा हटाएँ?
resources-delete-ask = { $name }: जो आपको मिला, आपके पिन, समूह और पैक इस PC से हट जाएँगे।
resources-unused = इस्तेमाल न हो रही तस्वीरें और क्लिप
resources-unused-hint = कोई भी पिन इनसे नहीं जुड़ा है
resources-clean-up = साफ़ करें
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB
resources-terabytes = { $size } TB
uninstall-title = Impulse अनइंस्टॉल करें
uninstall-hint = ऐप और इस PC पर इसका रखा हुआ सब कुछ
uninstall = अनइंस्टॉल करें
uninstall-body = Impulse बंद होकर खुद को और इस PC पर रखा अपना सब कुछ हटा देगा। इसे वापस नहीं लाया जा सकता।
uninstall-data = आपके मैप, हॉटकी, सेटिंग, साइन-इन और डाउनलोड
uninstall-app = ऐप
uninstall-rule = रिमोट पैनल का फ़ायरवॉल नियम हटाएं
uninstall-rule-hint = Windows आपसे अनुमति मांगेगा।
uninstall-drive = Google Drive की कॉपी मिटाएं
uninstall-drive-hint = आपके दूसरे PC पर भी सिंक रुक जाएगा। जो उनमें पहले से है, वह वहीं रहेगा।
uninstall-stays = आपके गेम, उनके सेव और Wand को छुआ नहीं जाएगा।
uninstall-step-copy = तैयारी हो रही है...
uninstall-step-rule = Windows का इंतज़ार है...
uninstall-step-drive = Google Drive खाली हो रहा है...
uninstall-denied = Windows, Impulse को उसकी अपनी फ़ाइल हटाने नहीं दे रहा। Impulse को एडमिनिस्ट्रेटर के रूप में शुरू करें और फिर कोशिश करें।
uninstall-failed = Impulse अनइंस्टॉल शुरू नहीं कर सका। इस PC से कुछ नहीं हटाया गया।
uninstall-rule-declined = फ़ायरवॉल नियम के लिए आपकी अनुमति चाहिए। फिर कोशिश करें, या इसे रहने देने के लिए टिक हटाएं।
uninstall-rule-failed = फ़ायरवॉल नियम हटाया नहीं जा सका। इसे रहने देने के लिए टिक हटाएं।
uninstall-drive-failed = Google Drive पूरी तरह खाली नहीं हुआ। फिर कोशिश करें, या जो बचा है उसे रहने देने के लिए टिक हटाएं।
uninstall-in-use = Impulse की कोई फ़ाइल अभी भी इस्तेमाल में है। इसके साथ खेले गए गेम बंद करें और फिर से कोशिश वाला बटन दबाएं। रद्द करने पर बाकी सब वहीं रहेगा।

## Log

log-title = लॉग
log-error = त्रुटि
log-warn = चेतावनी
log-info = जानकारी
log-debug = डीबग
log-filter = लॉग फ़िल्टर करें
log-follow = फ़ॉलो करें
log-copy-all = सब कॉपी करें
log-copy = { $count } कॉपी करें
log-copied = कॉपी हो गया
log-clear = साफ़ करें
log-folder = फ़ोल्डर
log-detail-empty = पूरा रिकॉर्ड पढ़ने और चुनने के लिए किसी पंक्ति पर क्लिक करें

## About

about-version = वर्शन { $version }
about-tagline = मुफ़्त और ओपन सोर्स
about-intro = Impulse को एक व्यक्ति ने अपने खाली समय में बनाया है। यह मुफ़्त और ओपन सोर्स है। एक स्टार, बग रिपोर्ट या कॉफ़ी ही इसे चलाए रखती है।
about-github = GitHub
about-github-hint = कोड और रिलीज़; आपका एक स्टार दूसरों को इसे खोजने में मदद करता है
about-star = स्टार दें
about-discord = Discord
about-discord-hint = सवाल, गेम और फ़ीचर के अनुरोध, बातचीत
about-join = जुड़ें
about-bug = कोई बग मिला?
about-bug-hint = क्या हुआ और क्या होना चाहिए था; लॉग इसमें मदद करता है
about-report = रिपोर्ट करें
about-support = Impulse को सपोर्ट करें
about-support-hint = मुफ़्त और ओपन सोर्स; एक कॉफ़ी अगले अपडेट में मदद करती है
about-coffee = कॉफ़ी खरीदें
about-contact = संपर्क
about-contact-hint = कुछ और, या कोई निजी बात: { $address }
about-email = ईमेल

## Updates

update-title = अपडेट
update-state-idle = वर्शन { $version }
update-state-current = आप नवीनतम वर्शन { $version } पर हैं
update-state-checking = अपडेट की जाँच हो रही है...
update-state-available = वर्शन { $version } उपलब्ध है
update-state-available-unreached = वर्शन { $version } उपलब्ध है, लेकिन रिलीज़ फ़ीड तक नहीं पहुँच सका
update-state-downloading = { $version } डाउनलोड हो रहा है...
update-state-ready = { $version } तैयार है: इंस्टॉल करने के लिए Impulse फिर से शुरू करें
update-state-permission = { $version } तैयार है। "अभी रीस्टार्ट करें" दबाएं, फिर Windows इसे इंस्टॉल करने की अनुमति मांगेगा।
update-check-failed = रिलीज़ फ़ीड तक नहीं पहुँच सका
update-install-failed = अपडेट इंस्टॉल नहीं हो सका
update-check = अभी जाँचें
update-changelog = चेंजलॉग
update-channel = अपडेट चैनल
update-channel-hint = प्री-रिलीज़ जल्दी आते हैं, कम परखे हुए होते हैं; स्टेबल कभी पुराने वर्शन पर नहीं जाता
update-channel-stable = स्टेबल
update-channel-pre = प्री-रिलीज़
update-auto = अपडेट जाँचें
update-auto-hint = शुरू होने पर और हर कुछ घंटों में; आपके बारे में कुछ भी नहीं भेजा जाता
update-title-available = अपडेट उपलब्ध है
update-title-new = { $version } में नया क्या है
update-from-to = { $current } से { $latest } तक
update-later = बाद में
update-restart = अभी रीस्टार्ट करें
update-close = बंद करें
update-busy = एक ट्रेनर चल रहा है: Impulse बंद करने पर अपडेट इंस्टॉल होगा
update-at-quit = Impulse से बाहर निकलने पर अपडेट इंस्टॉल होगा
update-no-notes = कोई रिलीज़ नोट नहीं
update-chip-available = अपडेट { $version }
update-chip-downloading = डाउनलोड हो रहा है...
update-ask-title = { $version } पर अपडेट करने के लिए रीस्टार्ट करें?
update-ask = वरना Impulse बंद करने पर यह इंस्टॉल होगा।
update-ask-permission = Impulse जिस फ़ोल्डर में है उसे केवल एडमिनिस्ट्रेटर बदल सकता है, इसलिए Windows आपसे अनुमति मांगेगा। Impulse.exe को किसी दूसरे फ़ोल्डर में ले जाएं, तो अपडेट अपने आप इंस्टॉल होंगे।
update-changelog-hint = हर रिलीज़ में क्या बदला
update-open = खोलें

## Help

help = मदद
help-filter = मदद खोजें
help-tour = टूर
help-no-match = कुछ मेल नहीं खाया: Discord पर पूछें
tour-next = अगला
tour-done = हो गया
tour-back = पिछला
tour-skip = चरण छोड़ें
tour-exit = टूर समाप्त करें
tour-missing = यह स्क्रीन पर नहीं है: यह चरण छोड़ें या टूर समाप्त करें।
tour-onboarding-title = शुरुआत करना
tour-onboarding-keywords = start first basics overview where tour welcome शुरुआत परिचय टूर
tour-onboarding-search = यहाँ ट्रेनर वाला कोई भी गेम खोजें, या कहीं भी Ctrl K दबाएँ।
tour-onboarding-search-own = यहाँ अपने गेम खोजें, या कहीं भी Ctrl K दबाएँ।
tour-onboarding-add = सूची में कोई गेम नहीं दिख रहा? उसकी .exe फ़ाइल से यहाँ जोड़ें।
tour-onboarding-links = खबरों से जुड़े रहने के लिए हमारे Discord से जुड़ें, GitHub पर बग रिपोर्ट करें, या स्पॉन्सर बनकर Impulse को सपोर्ट करें।
tour-onboarding-log = कुछ गड़बड़ हो गई? यहाँ मौजूद लॉग बताता है क्यों। समस्या दर्ज करते समय कृपया इसे साथ जोड़ें।
tour-onboarding-hotkey = कुंजी सेट करने के लिए कीकैप पर क्लिक करें। कीबोर्ड आइकन से और कुंजियाँ सेट करें।
tour-onboarding-hotkeys = गेम चलने के दौरान हॉटकी काम करती हैं। विकल्पों के लिए किसी कीकैप पर राइट-क्लिक करें।
tour-onboarding-settings = ओवरले, हॉटकी, आवाज़ें, भाषा और Impulse का रूप सेट करने के लिए सेटिंग खोलें।
tour-onboarding-remote = अपने फ़ोन से, या Steam ओवरले के वेब ब्राउज़र से अपने मॉड कंट्रोल करें।
tour-onboarding-help = कहीं अटक गए? टूर और सवाल-जवाब यहाँ हैं, और F1 से भी ये खुलते हैं।
tour-map-title = मैप
tour-map-view = यहाँ चुनें कि मैप पर क्या दिखेगा, या अपने चुने हुए फ़िल्टर को एक व्यू के रूप में सेव करें ताकि एक क्लिक में उन पर लौट सकें। पैक के साथ भी उनके अपने व्यू आ सकते हैं।
tour-map-menus = किसी पंक्ति पर राइट क्लिक करके केवल वही समूह दिखाएँ, उसके सभी पिन मिले हुए चिह्नित करें, या अपना बनाया समूह एडिट करें। मैप पर राइट क्लिक करके वहाँ अपना पिन जोड़ें, या अगर ट्रेनर सपोर्ट करता हो तो वहाँ टेलीपोर्ट करें।
tour-map-pins = मैप के पिन सीधे गेम में ही दिख सकते हैं। यह बटन उनकी सेटिंग खोलता है, और Ctrl P भी।
tour-map-pins-on = इन्हें यहाँ से चालू करें। इसके बाद इस पैनल में उनकी दिखावट और दूरी के विकल्प भी दिखेंगे।
tour-map-layers = मैप का स्टाइल बदलें और चुनें कि उस पर क्या दिखे।
tour-map-more = इस मेनू में आपकी जगह पर पिन लगाने, पैक और मैप की कुंजियों के विकल्प हैं। आगे बढ़ने के लिए इसे खोलें।
tour-map-pin-here = गेम चलते समय, जहाँ आप खड़े हैं वहाँ एक पिन लगाएँ, चाहें तो स्क्रीनशॉट के साथ। दोनों की हॉटकी गेम के अंदर भी काम करती हैं।
tour-map-packs = क्या मैप पुराना हो गया है, या छोटी चीज़ें छूट गई हैं? किसी दूसरे खिलाड़ी का पैक उनके पिन जोड़ता है, गेम से हट चुके पिन छिपाता है और खिसक चुके पिन को सही जगह ले जाता है। यहाँ कोई पैक इम्पोर्ट करें, या साझा करने के लिए अपना पैक एक्सपोर्ट करें। आप किसी भी समय पैक को बंद कर सकते हैं, और आपके अपने पिन वैसे ही बने रहेंगे।
tour-map-again = आप यहाँ से किसी भी समय यह टूर फिर से शुरू कर सकते हैं।

## Wand

wand-store-maps = मैप
wand-store-maps-hint = पिन, क्षेत्र और आइकन
wand-store-catalog = कैटलॉग
wand-store-catalog-hint = गेम और आपका अकाउंट नाम
wand-store-trainers = ट्रेनर
wand-store-trainers-hint = चीट सूचियाँ
wand-store-trainer-files = ट्रेनर फ़ाइलें
wand-store-trainer-files-hint = CDN से ट्रेनर DLL
wand-store-browser = ब्राउज़र
wand-store-browser-hint = WebView2 कैश
wand-engine = Wand ट्रेनर
wand-mod-broken = इस ट्रेनर के लिए यह मॉड खराब बताया गया है।
wand-engine-hint = Wand के कैटलॉग के ट्रेनर, जो Wand के रनटाइम से चलते हैं। इसके लिए आपका Wand अकाउंट और इसके कॉम्पोनेंट चाहिए।
wand-engine-tag = Wand
wand-engine-about = हज़ारों गेम के लिए Wand कैटलॉग के ट्रेनर, जिनमें रिलीज़ नोट, आपके गेम बिल्ड की जाँच और आपकी लोकेशन वाले मैप शामिल हैं।
wand-engine-needs-account = आपका Wand अकाउंट
wand-engine-needs-parts = Wand के कॉम्पोनेंट, जो डाउनलोड करें दबाने पर डाउनलोड होते हैं
wand-folder = Wand फ़ोल्डर
wand-folder-hint = जहाँ से ट्रेनर बाइनरी पढ़ी जाती हैं
wand-folder-empty = इस फ़ोल्डर में कोई Wand ट्रेनर फ़ाइल नहीं है
wand-folder-unset = Wand की ट्रेनर फ़ाइलें गायब हैं
wand-folder-real = इंस्टॉल किया गया Wand
wand-folder-ours = Impulse की अपनी कॉपी
wand-part-files = ट्रेनर फ़ाइलें
wand-part-files-site = या Wand को इसकी साइट से इंस्टॉल करें
wand-part-files-about = Wand की वे फ़ाइलें जो ट्रेनर चलाती हैं, लगभग 70 MB
wand-part-files-real = इंस्टॉल किए गए Wand से पढ़ी जाती हैं, जो खुद अपडेट होता है
wand-part-files-ours = Impulse इन्हें रखता और अपडेट करता है
wand-part-browser = WebView2 Runtime
wand-part-browser-about = साइन इन करने के लिए Microsoft का ब्राउज़र, लगभग 300 MB
tables-name = चीट टेबल
tables-kind = Cheat Engine टेबल
tables-kind-about = टेबल एक .CT फ़ाइल होती है जिसे खिलाड़ी शेयर करते हैं। आपका अपना Cheat Engine इसे पर्दे के पीछे चलाता है; हो सकता है यह हर गेम वर्शन पर न चले।
tables-kind-off = बंद करने पर गेम का कोड वापस पहले जैसा होता है, मॉड द्वारा लिखे मान नहीं
tables-engine = CE टेबल
tables-engine-hint = आपके द्वारा इम्पोर्ट की गई या प्लगइन से आई टेबल, जिन्हें आपका अपना Cheat Engine पर्दे के पीछे चलाता है। इसके लिए Cheat Engine इंस्टॉल होना चाहिए।
tables-engine-tag = CE
tables-engine-about = खिलाड़ियों द्वारा शेयर की गई टेबल (.CT फ़ाइलें) उन गेम के लिए जो किसी कैटलॉग में नहीं हैं, या बेहतर ट्रेनर के लिए। आपका अपना Cheat Engine इन्हें पर्दे के पीछे चलाता है।
tables-engine-needs-install = आपका इंस्टॉल किया हुआ Cheat Engine
tables-engine-needs-tables = आपकी डाउनलोड की गई टेबल, या उन्हें लाने वाला कोई प्लगइन
tables-folder = Cheat Engine फ़ोल्डर
tables-folder-hint = जहाँ से चीट टेबल के लिए Cheat Engine कॉपी किया जाता है
tables-folder-empty = इस फ़ोल्डर में कोई Cheat Engine नहीं है
tables-folder-ours = यह Impulse की अपनी कॉपी है, मूल Cheat Engine इंस्टॉलेशन चुनें
tables-folder-old = Cheat Engine { $version } बहुत पुराना है, टेबल के लिए { $oldest } या नया चाहिए
tables-part-about = चीट टेबल चलाता है, लगभग 90 MB
tables-part-site = इसे इसके निर्माता की साइट से डाउनलोड करें
tables-read-failed = Cheat Engine इस टेबल को पढ़ नहीं सका
tables-start-failed = Cheat Engine शुरू नहीं हुआ
tables-get-changed = डाउनलोड किया गया इंस्टॉलर वह Cheat Engine इंस्टॉलर नहीं है जिसे Impulse जानता है
tables-get-unfinished = Cheat Engine इंस्टॉलर पूरा नहीं हुआ
tables-not-a-table = Cheat Engine टेबल नहीं है
tables-step-checked = फ़ाइल जाँची गई
tables-step-checked-detail = Cheat Engine टेबल, { $count } रिकॉर्ड
tables-step-copying = Impulse के लिए Cheat Engine कॉपी हो रहा है
tables-step-copying-detail = केवल पहली बार, एक बार के लिए
tables-step-reading = टेबल पढ़ी जा रही है
tables-step-reading-detail = लगभग एक सेकंड
tables-taken = यह फ़ाइल पहले से { $name } टेबल है
tables-changed = फ़ाइल जाँचने के बाद से यह टेबल बदल गई है
tables-ce-closed = Cheat Engine बंद हो गया
tables-set-refused = हो सकता है यह टेबल इस गेम वर्शन के लिए न हो
tables-unreached = अभी यहाँ तक नहीं पहुँचे: खेलते रहें और फिर कोशिश करें
tables-text-long = अधिकतम { $count } अक्षर
tables-bytes-long = अधिकतम { $count } बाइट
tables-bytes-bad = हेक्स बाइट्स, जैसे 90 90 ??
tables-ungrouped = सामान्य
tables-freeze = फ़्रीज़
tables-unsupported-lua = Lua
tables-unsupported-other = दूसरा प्रकार
tables-lua-about = { $count ->
    [one] { $name } का एक रिकॉर्ड Lua चलाता है
   *[other] { $count } के { $name } रिकॉर्ड Lua चलाते हैं
}। Lua इस PC पर वह सब कुछ कर सकता है जो आप कर सकते हैं। इस टेबल पर तभी भरोसा करें जब आपको इसके सोर्स पर भरोसा हो।
tables-lua-about-start = { $count ->
    [0] { $name } शुरू होते ही Lua चलाती है
    [one] { $name } शुरू होते ही Lua चलाती है, और एक रिकॉर्ड भी
   *[other] { $name } शुरू होते ही Lua चलाती है, और { $count } रिकॉर्ड भी
}। Lua इस PC पर वह सब कुछ कर सकता है जो आप कर सकते हैं। इस टेबल पर तभी भरोसा करें जब आपको इसके सोर्स पर भरोसा हो।
tables-trust-changed = इस बीच यह टेबल बदल गई
wand-files-unsigned = डाउनलोड की गई कोई फ़ाइल WeMod द्वारा हस्ताक्षरित नहीं है
wand-files-in-use = इस्तेमाल में, पहले ट्रेनर रोकें
wand-browser-unfinished = WebView2 इंस्टॉलर पूरा नहीं हुआ
wand-category-challenge = चैलेंज मॉड
wand-category-enemies = दुश्मन
wand-category-game = गेम
wand-category-inventory = इन्वेंट्री
wand-category-physics = फ़िज़िक्स
wand-category-player = प्लेयर
wand-category-stats = आँकड़े
wand-category-teleport = टेलीपोर्ट
wand-category-vehicles = वाहन
wand-category-weapons = हथियार
wand-signed-out = आपका Wand सेशन समाप्त हो गया है: फिर से साइन इन करें
wand-not-installed = आप Wand में साइन इन नहीं हैं
wand-login-refused = गलत ईमेल, यूज़रनेम या पासवर्ड
wand-login-unchecked = सुरक्षा जाँच स्वीकार नहीं हुई, फिर कोशिश करें
wand-login-unfinished = सुरक्षा जाँच पूरी नहीं हुई, फिर कोशिश करें
wand-form-google = Google से बने अकाउंट में अभी कोई पासवर्ड नहीं है: पासवर्ड सेट करने के लिए इसे रीसेट करें।
wand-form-wine = या Wand में साइन इन किसी Windows PC से %APPDATA%\wemod को ~/.local/share/impulse/Roaming/wemod में कॉपी करें और फिर से शुरू करें।
wand-probe-failed = Wand से कनेक्शन जाँच भी विफल रही। अपना कनेक्शन, VPN या प्रॉक्सी सेटिंग जाँचें
wand-probe-ok = Wand से कनेक्शन जाँच सफल रही, लेकिन API अनुरोध किसी अज्ञात कारण से विफल हो गया
wand-proxy-missing = Wand के फ़ोल्डर में GameLauncher.exe नहीं है, Wand को अपडेट करें या इसका मौजूदा फ़ोल्डर सेट करें
wand-proxy-failed = गेम को उसके एंटी-चीट के बिना शुरू करने के लिए तैयार नहीं किया जा सका
wand-proxy-restart = गेम का एंटी-चीट चल रहा है: गेम बंद करें और इसे ट्रेनर के साथ शुरू करें
wand-service-silent = Wand की सेवा ने जवाब नहीं दिया, Wand को अपडेट करें या इसका मौजूदा फ़ोल्डर सेट करें
wand-service-blocked = इस PC पर कोई चीज़ लोकल कनेक्शन ब्लॉक कर रही है। अपना एंटीवायरस, VPN या AdGuard जाँचें
wand-service-taken = गेम में कोई दूसरा ट्रेनर अभी चल रहा है: गेम फिर से शुरू करें, फिर कोशिश करें
wand-activate-unsupported = इस ट्रेनर को लोड करने के लिए Wand के अपने तरीके की ज़रूरत है, जो अभी सपोर्ट नहीं है
wand-trainer-file-missing = ट्रेनर फ़ाइल नहीं मिली (404): गेम फिर से खोलें या Wand में ट्रेनर को एक बार चलाएँ

## Panel

panel-drawer-close = बंद करें
panel-enter-fullscreen = फ़ुलस्क्रीन खोलें
panel-exit-fullscreen = फ़ुलस्क्रीन बंद करें
panel-search-clear = खोज साफ़ करें
panel-link-open = ऑनलाइन
panel-link-connecting = जुड़ रहा है
panel-link-lost = ऑफ़लाइन
panel-connection-title = कनेक्शन
panel-connection-pairing = किसी दूसरे डिवाइस को पेयर करने के लिए, Impulse के टाइटल बार में फ़ोन बटन पर क्लिक करें और उससे QR कोड स्कैन करें।
panel-connection-follows = भाषा और थीम Impulse के अनुसार बदलते हैं।
panel-connection-address = PC
panel-connection-link = लिंक
panel-connection-since = कब से
panel-link-lost-body = लिंक टूट गया। जब तक Impulse फिर जवाब नहीं देता, मॉड इंतज़ार कर रहे हैं।
panel-placeholder-refused = पेयरिंग विफल
panel-placeholder-refused-body = कोड का इस्तेमाल हो चुका है, उसकी समय-सीमा समाप्त हो गई है या बहुत बार कोशिश की गई है। Impulse में QR कोड फिर से स्कैन करें।
panel-placeholder-outdated = रीलोड ज़रूरी है
panel-placeholder-outdated-body = Impulse अपडेट हो गया है: यह पेज उससे पुराना है।
panel-placeholder-reload = रीलोड करें
panel-placeholder-offline = कनेक्ट नहीं है
panel-offline-step-1 = अपने PC पर Impulse खोलें।
panel-offline-step-2 = इसके टाइटल बार में फ़ोन बटन पर क्लिक करें।
panel-offline-step-3 = फ़ोन एक्सेस चालू करें और QR कोड स्कैन करें।
panel-offline-step-4 = इस डिवाइस को उसी नेटवर्क पर रखें।
panel-placeholder-connecting = Impulse से जुड़ रहा है
panel-placeholder-pick = कोई गेम चुनें
panel-placeholder-pick-body = कोई गेम खुला नहीं है। लाइब्रेरी खोलें और कोई चुनें।
panel-placeholder-browse = लाइब्रेरी खोलें
panel-library-title = लाइब्रेरी
panel-library-count = { $count ->
    [one] { $count } गेम
   *[other] { $count } गेम
}
panel-library-search = गेम खोजें
panel-library-playing = अभी खेल रहे हैं
panel-library-favorites = पसंदीदा
panel-library-all = सभी गेम
panel-library-live = लाइव
panel-library-no-match = “{ $query }” से कोई गेम मेल नहीं खाता
panel-library-empty = लाइब्रेरी खाली है।
panel-game-start = गेम और ट्रेनर शुरू करें
panel-game-stop = ट्रेनर रोकें
panel-game-favorite = पसंदीदा में जोड़ें
panel-game-unfavorite = पसंदीदा से हटाएँ
panel-run-idle = नहीं चल रहा
panel-run-starting = शुरू हो रहा है
panel-run-live = ट्रेनर चालू
panel-run-stopping = रुक रहा है
panel-run-failed = विफल
panel-run-start = शुरू करें
panel-run-attach = अटैच करें
panel-run-stop = रोकें
panel-session = सेशन
panel-session-on = { $on }/{ $toggles } चालू
panel-sheet-none = अभी कोई ट्रेनर नहीं
panel-sheet-none-body = इस गेम के लिए अभी कोई ट्रेनर नहीं है। जैसे ही कोई ट्रेनर आएगा, Impulse इसे लाइब्रेरी में दिखा देगा।
panel-sheet-pending = चीट सूची लोड हो रही है
panel-sheet-failed = चीट सूची डाउनलोड नहीं हुई
panel-sheet-search = मॉड खोजें
panel-sheet-start-first = मॉड इस्तेमाल करने के लिए गेम शुरू करें।
panel-sheet-no-match = “{ $query }” से कोई मॉड मेल नहीं खाता
panel-sheet-refused = { $count ->
    [one] { $count } मॉड लागू नहीं हुआ: हो सकता है ट्रेनर इस गेम वर्शन के लिए न हो
   *[other] { $count } मॉड लागू नहीं हुए: हो सकता है ट्रेनर इस गेम वर्शन के लिए न हो
}
panel-sheet-refused-body = इस सेशन के लिए इन्हें नीचे चिह्नित किया गया है।
panel-sheet-matches = { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
panel-section-mods = { $count ->
    [one] { $count } मॉड
   *[other] { $count } मॉड
}
panel-section-unsupported = { $count } सपोर्ट नहीं हैं: { $kinds }
panel-section-unsupported-found = { $count } सपोर्ट नहीं हैं
panel-cheat-pin = { $name } पिन करें
panel-cheat-unpin = { $name } अनपिन करें
panel-cheat-keys = हॉटकी: { $keys }
panel-cheat-collections = कलेक्शन: { $names }
panel-off = बंद
panel-on = चालू
panel-cheat-waits = पहले { $name } चालू करें
panel-cheat-unsupported = सपोर्ट नहीं है
panel-cheat-refused = लागू नहीं हुआ
panel-cheat-sent = { $value } भेजा गया
panel-cheat-game = गेम { $value }
panel-actions-reset = रीसेट करें
panel-collections-all = सभी
panel-collections-activate = चालू करें
panel-collections-off = बंद करें
panel-collections-empty = इसमें अभी कोई मॉड नहीं है
panel-reset-title = सभी मॉड बंद करें?
panel-reset-body = अब सभी मॉड बंद हो जाएँगे। पिन और कलेक्शन बने रहेंगे।
panel-cancel = रद्द करें
panel-control-press = चलाएँ
panel-control-apply = लागू करें
panel-control-add = जोड़ें
panel-control-choose = चुनें…
panel-control-send = भेजें
panel-control-value-placeholder = मान
panel-control-text-placeholder = टेक्स्ट
panel-control-bytes-placeholder = हेक्स बाइट्स
panel-control-staged = लागू नहीं हुआ
panel-control-value = { $name }: मान
panel-control-decrease = { $name } घटाएँ
panel-control-increase = { $name } बढ़ाएँ
panel-control-no-options = कोई विकल्प नहीं
panel-notes = नोट्स
panel-note-dismiss = बंद करें
panel-scan = QR कोड स्कैन करें
panel-map = मैप
panel-map-loading = मैप लोड हो रहा है
panel-map-failed = मैप लोड नहीं हो सका
panel-map-retry = फिर कोशिश करें
panel-map-missing = कुछ टाइल गायब हैं
panel-map-browse = जगहें
panel-map-search = जगहें और समूह खोजें
panel-map-search-in = इस समूह में खोजें
panel-map-view = व्यू
panel-map-view-count = { $view } ({ $count })
panel-map-built-in = बिल्ट-इन
panel-map-my-views = मेरे व्यू
panel-map-everything = सब कुछ
panel-map-nothing = कुछ नहीं
panel-map-custom = कस्टम
panel-map-unlisted = सेव किया व्यू
panel-map-changed = बदला हुआ
panel-map-found = मिल गया
panel-map-unfound = नहीं मिला
panel-map-found-in = मिले · { $group }
panel-map-progress = { $done } / { $total } · { $percent }%
panel-map-on-map = मैप पर
panel-map-show-only = केवल यही दिखाएँ
panel-map-teleportable = केवल टेलीपोर्ट योग्य
panel-map-my-pins = मेरे पिन
panel-map-pack-pins = पैक पिन
panel-map-manage = छिपे और खाली समूह दिखाएँ
panel-map-matches = केवल मेल खाने वाले समूह दिखाएँ
panel-map-layers = लेयर
panel-map-style = मैप स्टाइल
panel-map-labels = जगहों के नाम
panel-map-regions = क्षेत्र
panel-map-clusters = पास के पिन समूहित करें
panel-map-groups = समूह
panel-map-empty = कोई जगह मेल नहीं खाती
panel-map-zoom-in = ज़ूम इन
panel-map-zoom-out = ज़ूम आउट
panel-map-tilt = झुकाव
panel-map-fit = व्यू रीसेट करें
panel-map-card-failed = विवरण लोड नहीं हो सका
panel-map-photo = फ़ोटो
panel-map-photo-failed = यह फ़ोटो लोड नहीं हो सकी
panel-map-mine = मेरा पिन
panel-map-above = ज़मीन के ऊपर
panel-map-below = ज़मीन के नीचे
panel-map-stack = यहाँ की जगहें
panel-map-next = अगला
panel-map-previous = पिछला
panel-map-track = ट्रैक
panel-map-stop = रोकें
panel-map-follow = प्लेयर को फ़ॉलो करें
panel-map-unfollow = फ़ॉलो करना बंद करें
panel-map-teleport = टेलीपोर्ट
panel-map-teleport-confirm = { $name } पर टेलीपोर्ट करें?
panel-map-start = ट्रेनर नहीं चल रहा
panel-map-teleport-done = टेलीपोर्ट हो गया
panel-map-no-fix = प्लेयर की लोकेशन का इंतज़ार है
panel-map-no-height = प्लेयर की ऊँचाई उपलब्ध नहीं
panel-map-refused = कार्रवाई विफल। अपने PC पर मैप जाँचें।

## Android app

android-pair-title = अपने PC से पेयर करें
android-pair-body = अपने PC पर Impulse में, टाइटल बार के फ़ोन बटन पर क्लिक करें और उसका QR कोड स्कैन करें।
android-scan = QR कोड स्कैन करें
android-scan-prompt = Impulse में दिख रहे QR कोड की ओर कैमरा करें
android-scan-wrong = यह Impulse का QR कोड नहीं है
android-connecting = Impulse से जुड़ रहा है
android-unreachable-title = Impulse तक नहीं पहुँच सका
android-unreachable-body = जाँचें कि Impulse खुला है, फ़ोन एक्सेस चालू है और दोनों एक ही नेटवर्क पर हैं।
android-retry = फिर कोशिश करें
android-camera-off-title = कैमरे की अनुमति नहीं है
android-camera-off-body = QR कोड स्कैन करने के लिए सेटिंग में कैमरे की अनुमति दें।
android-network-off-title = लोकल नेटवर्क की अनुमति नहीं है
android-network-off-body = अपने PC तक पहुँचने के लिए सेटिंग में आस-पास के डिवाइस की अनुमति दें।
android-settings = सेटिंग खोलें
android-webview-old-title = Android System WebView अपडेट करें
android-webview-old-body = पैनल दिखाने के लिए यह वर्शन बहुत पुराना है।
android-update = अपडेट करें
android-app-update = ऐप का नया वर्शन आ गया है
android-app-update-failed = अपडेट नहीं हो सका
android-close = बंद करें

## SYNC
sync-title = अपने मैप हर PC पर रखें
sync-intro = एक बार Google से साइन इन करें। मिले हुए पिन और आपके बनाए पिन Impulse वाले हर PC पर आपके साथ रहेंगे।
sync-connect = Google Drive जोड़ें
sync-reconnect = फिर से जोड़ें
sync-waiting = अपने ब्राउज़र में साइन-इन पूरा करें।
sync-open-again = ब्राउज़र फिर से खोलें
sync-cancel = रद्द करें
sync-refused = कुछ भी कनेक्ट नहीं हुआ।
sync-not-connected = साइन इन नहीं हो सका। फिर कोशिश करें।
sync-unreachable = Google Drive से संपर्क नहीं हो सका।
sync-note-folder = आपके Drive में केवल Impulse का अपना छिपा फ़ोल्डर। आपकी बाकी फ़ाइलें पहुँच से बाहर रहती हैं।
sync-note-newest = हर पिन के लिए सबसे नया बदलाव लागू होता है। कुछ नहीं पूछा जाता।
sync-note-disconnect = कभी भी डिस्कनेक्ट करें। जो सिंक हुआ था वह इस PC पर बना रहता है।
sync-kept = सिंक किया गया
sync-kind-maps = मैप प्रगति और पिन
sync-kind-maps-hint = मिले हुए पिन, आपके पिन, समूह, आइकन
sync-kind-files = तस्वीरें और क्लिप
sync-kind-files-hint = आपके पिन का मीडिया
sync-kind-keys = हॉटकी
sync-kind-keys-hint = ऐप की और हर ट्रेनर की कुंजियाँ
sync-connected = Google Drive, जुड़ा हुआ
sync-disconnect = डिस्कनेक्ट करें
sync-state-synced = सिंक हो गया
sync-state-synced-now = अभी-अभी सिंक हुआ
sync-state-synced-minutes = { $n } मिनट पहले सिंक हुआ
sync-state-synced-hours = { $n } घंटे पहले सिंक हुआ
sync-state-syncing = सिंक हो रहा है
sync-state-unchecked = अभी सिंक नहीं हुआ
sync-state-offline = ऑफ़लाइन
sync-state-signed-out = फिर से साइन इन करें
sync-state-full = Google Drive भरा हुआ है
sync-state-failed = पिछला सिंक विफल रहा
sync-about-synced = हर कुछ मिनट में और आपके कुछ बदलने पर जाँचता है
sync-about-manual = ऑटोमैटिक सिंक बंद है
sync-about-checking = Google Drive जाँचा जा रहा है
sync-about-progress = { $of } में से मैप { $done }
sync-about-files = तस्वीरें और क्लिप, { $of } में से { $done }
sync-about-writing = Google Drive में सेव हो रहा है
sync-about-offline = नेटवर्क वापस आने तक बदलाव यहीं इंतज़ार कर रहे हैं
sync-about-offline-manual = नेटवर्क वापस आने पर अभी सिंक करें दबाएँ
sync-about-failed = कुछ मिनट में फिर कोशिश हो रही है
sync-about-failed-manual = फिर कोशिश करने के लिए अभी सिंक करें दबाएँ
sync-about-unchecked = यहाँ हुए बदलाव भेजने के लिए अभी सिंक करें दबाएँ
sync-about-pending = पहली जाँच अभी नहीं चली है
sync-signed-out-title = Google अब सेव किया हुआ साइन-इन स्वीकार नहीं करता।
sync-signed-out-hint = कुछ भी खोया नहीं है: बदलाव इस PC पर इंतज़ार कर रहे हैं।
sync-full-title = Google Drive भरा हुआ है।
sync-full-hint = जगह खाली होने तक कुछ भी सिंक नहीं होगा।
sync-files-full-hint = तस्वीरें और क्लिप जगह मिलने का इंतज़ार कर रही हैं। प्रगति और पिन सिंक होते रहेंगे।
sync-now = अभी सिंक करें
sync-in-drive = Google Drive में
sync-in-drive-hint = वह सब जो Impulse वहाँ रखता है
sync-in-drive-of = वह सब जो Impulse वहाँ रखता है, आपके { $size } में से
sync-auto = अपने-आप सिंक करें
sync-auto-hint = किसी बदलाव पर, शुरू होने पर और हर कुछ मिनट में
sync-stays = हर PC पर अलग रहता है: कैमरा और व्यू, इंस्टॉल, विंडो।
sync-privacy = गोपनीयता नीति

## Table search

# your-tables-find = Find tables
# your-tables-get-finder = Get a plugin that finds them
# your-tables-none-hint = { $about } A plugin can look for one on the sites players use.
# discovery-hint = { $count ->
#     [one] The name goes to the site below, through { $plugin }. Nothing else does.
#    *[other] The name goes to the { $count } sites below, through { $plugin }. Nothing else does.
# }
# discovery-query = Name of the game
# discovery-col-table = Table
# discovery-col-version = For version
# discovery-col-date = Date
# discovery-col-site = Site
# discovery-site-found = { $count ->
#     [one] { $count } found
#    *[other] { $count } found
# }
# discovery-site-none = Nothing there
# discovery-site-wait = { $minutes ->
#     [one] Busy, again in { $minutes } minute
#    *[other] Busy, again in { $minutes } minutes
# }
# discovery-site-closed = Lets no programs in
# discovery-site-open = Open
# discovery-unchecked = Impulse does not check what a table does. Your Cheat Engine runs its scripts.
# discovery-add = Add
# discovery-added = Added
# discovery-in-library = { $file } is in your tables
# discovery-use = Use it for { $game }
# discovery-search = Search
# discovery-long = Sites often use a shorter name. Try { $name }, or import a file you have.
# discovery-loading = Looking for tables…
# discovery-downloading = Downloading table…
# discovery-empty = No site has a table under this name
# discovery-unavailable = Enable the tables engine to import a table.

# plugins-draft = Draft
# plugins-draft-hint = Runs a plugin from your folder and reloads it on every save, for this session only. You approve its access first.
# plugins-watch = Watch a folder
# plugins-digest = Digest
# plugins-watch-warning = Whoever can change this folder can run code with this access
# plugins-watch-approve = Approve and watch
# plugins-watching = Watching for this session: { $folder }
# plugins-watch-stop = Stop watching
# plugins-watch-review = Watching stopped: the draft asks for more
# plugins-watch-stopped = Watching stopped. Check the plugin and its folder before starting again.

# plugins-by = by { $author }
# plugins-adds = What it adds
# plugins-adds-dock = A dock in the overlay
# plugins-adds-panel = A panel on the game page
# plugins-adds-status = A line in the status bar
# plugins-adds-menu = An entry in a game's menu
# plugins-adds-command = A command in search
# plugins-adds-settings = A page of its own settings
# plugins-adds-looks = { $count ->
#     [one] A look in Appearance
#    *[other] { $count } looks in Appearance
# }
# plugins-adds-effects = Moving effects. They follow your Motion setting: still when reduced, off when none
# plugins-adds-maps = Maps for your games
# plugins-adds-pins = A pin style, on the map and in the game
# plugins-adds-pack = Cheat Engine tables that come with it
# plugins-adds-tables = A search for Cheat Engine tables, on the page of a game that has none
# plugins-adds-home = A full-screen home, in place of the library and the game page
# plugins-adds-session = The session view, in place of Impulse's own
# plugins-adds-found = What marks pins found, in place of Impulse's own
# plugins-adds-search = Results in search
# plugins-adds-background = Runs on a schedule
# plugins-adds-automation = Runs by itself
# plugins-approve-sub = by { $author }, from { $repo }. { $size }.
# plugins-trust = Install only plugins you trust.
# access-none = Asks for nothing
# access-sum-sees = Sees { $what }. It connects to nothing, so nothing leaves this PC.
# access-sum-sends = It can send your data out
# access-sum-sends-what = It reads { $what }, and it connects to { $hosts }. What it reads, it can send there.
# access-group-sends = It can send to { $host }
# access-group-changes = It changes
# access-group-sees = It sees
# access-group-connects = Connects to
# access-group-also = Also
# access-read-games = Your list of games: names, favorites, how many mods
# access-read-game = Which game is open
# access-read-run = Whether a game is running
# access-read-sheet = The open game's mods and collections
# access-read-values = The values you set in mods
# access-read-map = Which map is open and how much is found
# access-read-player = Where you are in the game, while a map shows it
# access-read-settings = Two settings: the banner and the trainer filter
# access-sees-games = Sees your list of games: names, favorites, how many mods
# access-sees-game = Sees which game is open
# access-sees-run = Sees whether a game is running
# access-sees-sheet = Sees the open game's mods and collections
# access-sees-values = Sees the values you set in mods
# access-sees-map = Sees which map is open and how much is found
# access-sees-player = Sees where you are in the game, while a map shows it
# access-sees-settings = Sees two settings: the banner and the trainer filter
# access-write-favorite = Adds and removes favorites
# access-write-selection = Opens a game's page, leaves a full-screen home and looks for games again
# access-write-collection = Turns collections on and off in a running game
# access-write-value = Changes mods in a running game
# access-write-found = Marks pins as found
# access-write-setting = Changes those two settings
# access-run = Starts games you press
# access-event-pin = Acts when a pin is found
# access-background = Runs on a schedule while Impulse is open
# access-storage = Keeps up to { $size } of its own data
# access-hosts = Connects to { $hosts }
# access-links = Opens links to { $hosts } in your browser
# plugins-update-title = Update { $name }?
# plugins-update-sub = from { $old } to { $new }, by { $author }, from { $repo }. { $size }.
# plugins-update-more = It asks for more: now it can send your data out
# plugins-group-new = New access
# plugins-group-before = As before
# plugins-group-parts = Parts
# plugins-gone = Gone
# plugins-update-keep = Keep { $version }
# plugins-update-approve = Approve and update
# plugins-watch-title = Watch { $name } for this session?
# plugins-watch-private = Impulse reloads what is saved there without asking again. Use a private folder, not a shared or synced one.
# access-table = Sees the game name you search for
# access-query = Sees what you search for
# access-found = Sees pins while you play to mark them as found
# access-search-out = Searching sends the game name you type to the sites below. It sees nothing else of yours.
# access-sum-empty = Asks for nothing. It reads nothing and connects to nothing.
# access-sum-changes = { $what }. It connects to nothing.
# access-sum-both = { $what }. It also sees { $reads }. It connects to nothing.
# access-event-live = Acts when mods go live
# access-event-end = Acts when a session ends
# plugins-trust-site = Install it only if you trust the author and the site.
# plugins-no-author = Author not named
# plugins-watch-foot = If its access changes, watching stops and asks.
# plugins-update-foot = { $version } stays as it is if you leave it.
# plugins-what-changed = What changed
# plugins-local = This PC
# plugins-path = Folder
# plugins-item = { $place }: { $title }

# plugins-kind-all = All
# plugins-kind-themes = Themes
# plugins-kind-interface = Interface
# plugins-kind-maps = Maps
# plugins-kind-tables = Tables
# plugins-kind-automation = Automation
# plugins-kind-pins = Pin styles
# plugins-kind-tools = Tools
# plugins-place-home = Home
# plugins-place-session = Session
# plugins-place-found = Found pins
# plugins-place-page = On the game page
# plugins-place-overlay = In the overlay
# plugins-place-status = In the status bar
# plugins-place-menu = Game menu
# plugins-place-command = Commands
# plugins-place-background = Schedule
# plugins-place-search = Search
# plugins-place-settings = Settings

# plugins-browse = Browse plugins
# plugins-search = search by name, author or text
# plugins-count = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }
# plugins-count-of = { $shown } of { $count }
# plugins-sort-name = By name
# plugins-sort-new = Newest first
# plugins-kind-more = More { $count }
# plugins-repo-all = All repositories
# plugins-works-here = Works here
# plugins-none-match = Nothing matches { $query }
# plugins-none-match-hint = { $count ->
#         [one] One repository was searched.
#        *[other] { $count } repositories were searched.
#     } A plugin from elsewhere can be added by its link.
# plugins-offline-copy = Offline. This is the copy from { $when }.
# plugins-repo-stale = { $name } did not answer. Its copy is from { $when }.
# plugins-no-description = No description
# plugins-no-readme = The author wrote no description
# plugins-not-stated = Not stated
# plugins-about = About
# plugins-changes = { $count ->
#     [0] Changes
#    *[other] Changes { $count }
#     }
# plugins-settings = Settings
# plugins-size = Size
# plugins-license = License
# plugins-source = Source
# plugins-support = Author
# plugins-can = What it can do
# plugins-looks = Looks / { $count }
# plugins-needs-app = Needs Impulse { $version }, this is { $current }
# plugins-needs-app-older = Version { $version } of this plugin still works here.
# plugins-withdrawn = { $repo } withdrew { $version } on { $date }
# plugins-withdrawn-reason = Its reason: { $reason }. Impulse turned it off here.
# plugins-two-repos = Two repositories have it
# plugins-follow = Use this one
# plugins-followed = Followed
# plugins-download-progress = { $done } of { $size }
# plugins-next-theme = Installed. Its look is not on yet
# plugins-next-place = Installed. Impulse's own { $place } is still in place
# plugins-next-tables = { $name } works now
# plugins-use = Use it
# plugins-show-where = Show me where
# plugins-not-now = Not now
# plugins-fail-network = Nothing was downloaded
# plugins-fail-hash = The file is not the one the repository listed
# plugins-fail-manifest = Its manifest has a mistake
# plugins-report = Report to copy
# plugins-tab-installed = Installed
# plugins-tab-places = Places
# plugins-tab-repos = Repositories
# plugins-tab-authors = For authors
# plugins-add = Add
# plugins-update = Update
# plugins-count-themes = { $count ->
#         [one] One theme
#        *[other] { $count } themes
#     }
# plugins-looking = Looking at what is there
# plugins-looking-hint = Impulse reads the list from { $host }. Nothing about you is sent.
# plugins-reading = Reading { $name }
# plugins-open = Open
# plugins-off = Turn off
# plugins-older = Install { $version }
# plugins-needs = Needs { $version }
# plugins-not-linux = Not on Linux
# plugins-not-windows = Not on Windows
# plugins-withdrawn-label = Withdrawn
# plugins-stale = Its repository did not answer
# plugins-offline = No connection
# plugins-offline-detail = Installed plugins work as they are. New ones and updates wait for the network.
# plugins-empty-catalog = No plugins in these repositories
# plugins-clear-search = Clear the search
# plugins-by-link = Add by link
# plugins-grid-back = All themes
# plugins-percent = { $count } %
# plugins-away = { $host } did not answer.
# plugins-interrupted = The download stopped at { $done }. Nothing was installed.
# plugins-no-space = No room on drive { $drive }
# plugins-space = It needs { $needed }, { $free } is free.
# plugins-bad-file = Impulse threw it away. Nothing was installed. The author may have replaced it a moment ago.
# plugins-again = Read the repository again
# plugins-failed = The plugin was not installed
# plugins-notes = The same settings are in Settings, Plugins, { $name }.
# plugins-yours = Yours
# plugins-next-fill = One thing to fill in before it works
# plugins-came-from = Comes from
# plugins-from-installed = { $from }, installed { $installed }
# plugins-from-checked = { $from }, installed { $installed }, checked { $checked }
# plugins-other-hint = Using the other one installs its copy of this plugin. You approve it first, and keep your settings.
# plugins-none-here = Nothing here works on this PC
# plugins-details = Details
# plugins-nothing-read = No repository answered
# plugins-next-use = Use in place of Impulse's own
# plugins-no-date = Date not stated
# plugins-support-link = Support
# plugins-no-readme-hint = What it adds and what it can do is shown above.

# plugins-own = Impulse's own
# plugins-repo-skipped = { $count ->
#         [one] One entry cannot be read
#        *[other] { $count } entries cannot be read
#     }
# plugins-repo-line-skipped = { $line }. { $count ->
#         [one] One entry cannot be read:
#        *[other] { $count } entries cannot be read:
#     }
# plugins-repo-why = see why
# plugins-file-at = { $file }, line { $line }, column { $column }
# plugins-field = { $field } is not a field.
# plugins-field-hint = { $field } is not a field. Did you mean { $near }?

# plugins-trying = Trying { $name }
# plugins-trying-hint = Yours comes back unless you keep this one
# plugins-try-keep = Keep
# plugins-try-back = Back to { $look }
# look-in-use = In use
# look-yours = Yours
# look-more = More themes
# look-effects = Its effects move with Motion, now { $motion }. Reduced keeps them still, None takes them away.
# look-by-impulse = Impulse
# look-browse = In Browse

# plugins-none-hint = A plugin adds to Impulse or takes the place of a part of it: a look, a home, maps, a search for tables. You see what it can do before it is installed.
# plugins-add-file = Add from a link or a file
# plugins-updates = { $count ->
#         [one] One update
#        *[other] { $count } updates
#     }
# plugins-updates-ask = { $count ->
#         [one] One asks for more access
#        *[other] { $count } ask for more access
#     }
# plugins-check = Check now
# plugins-checked = Checked { $when }
# plugins-update-all = Update all
# plugins-review = Review
# plugins-out = { $version } is out. Nothing new in access
# plugins-out-asks = { $version } is out and asks for more access
# plugins-updating = { $count ->
#         [one] Updating one plugin
#        *[other] Updating { $count } plugins
#     }
# plugins-updated = { $count } updated
# plugins-updated-row = Updated to { $version } just now
# plugins-whats-new = What's new
# plugins-on-not-in-place = On, but Impulse's own { $place } is in place
# plugins-one-at-a-time = One at a time
# plugins-one-hint = Turning one on turns the other off
# plugins-order = Order
# plugins-approved-on = You approved this on { $date }
# plugins-saved = Saved data
# plugins-clear-off = Turn it off to clear
# plugins-files = Files
# plugins-open-folder = Open the folder
# plugins-other-repos = Other repositories
# plugins-remove-title = Remove { $name }?
# plugins-remove-body = Its files go from this PC, { $size }.
# plugins-remove-keep = Keep its settings and saved data
# plugins-remove-keep-hint = { $size }. They are there if you install it again.
# plugins-stopped = Stopped after { $count } failures in a row, { $when }
# plugins-stopped-title = It stopped after { $count } failures in a row
# plugins-turn-on-again = Turn on again
# plugins-write-author = Write to the author
# plugins-changed = Its files are not the ones you approved
# plugins-reinstall = Install { $version } again
# plugins-safe-title = This start runs without plugins
# plugins-safe-hint = The last start did not finish. { $name } was starting when Impulse closed, so it may be the reason.
# plugins-safe-rest = Turn { $name } off, start the rest
# plugins-safe-all = Start all
# plugins-waits = Waits for the next start
# plugins-offline-hint = Installed plugins work. Last checked { $when }.
# plugins-on-pc = On this PC
# plugins-page = Its page
# plugins-part-position = { $place }, { $position } of { $count }
# plugins-no-update = Up to date
# plugins-always = Always
# plugins-see = See plugins
# plugins-no-start = The last start did not finish. You can start the plugins again here.
# plugins-save-first = It asks what to do with its settings and saved data
# plugins-faults = What failed
# plugins-disabled = Not running
# plugins-copy = Copy
# plugins-offline-label = Offline
# plugins-moving = position
# plugins-mods = Mods
# plugins-more-menu = More actions
# plugins-update-wait = Waiting to update
# plugins-home-help = The library and the game page
# plugins-session-help = The card beside the map
# plugins-found-help = What counts as found while you play
# plugins-page-help = Under the map, left to right
# plugins-overlay-help = Top right, downwards
# plugins-status-help = After the state
# plugins-checked-never = Not checked yet
# plugins-on-off = { $name }: on or off

# plugins-add-title = Add a plugin or a repository
# plugins-add-link = Link
# plugins-add-placeholder = owner/name, a GitHub link or an index.json
# plugins-add-look = Look
# plugins-add-looking = Looking at { $host }
# plugins-add-hint = Impulse looks what is there and tells you before it adds anything.
# plugins-add-local = From this PC
# plugins-drop = or drop one on the window
# plugins-drop-now = Drop to add { $file }
# plugins-found-repo = { $name }, a repository
# plugins-found-trust = Whoever runs it decides what it offers. Each plugin still asks you before it is installed.
# plugins-add-repo = Add repository
# plugins-found-one = One plugin, not a repository. Impulse looks at this address for its updates.
# plugins-see-page = See its page
# plugins-found-none = Nothing for Impulse there
# plugins-found-none-hint = The address answers, but it has no index.json and no manifest.json.
# plugins-not-address = This is not an address. Try owner/name, a GitHub link or the address of an index.json.
# plugins-repo-line = { $count ->
#         [one] One plugin
#        *[other] { $count } plugins
#     }, read { $when }
# plugins-repo-silent = Did not answer since { $date }. { $count ->
#         [one] One plugin in the last copy
#        *[other] { $count } plugins in the last copy
#     }
# plugins-repo-moved = It moved to { $address }
# plugins-repo-remove = Remove { $name }?
# plugins-repo-remove-body = { $count ->
#         [one] One plugin from it is installed. It stays and works, and gets no more updates.
#        *[other] { $count } plugins from it are installed. They stay and work, and get no more updates.
#     }
# plugins-direct = Plugins followed by their own address
# plugins-reloaded = Reloaded at { $time }, in { $ms } ms
# plugins-not-loaded = This save did not load: { $count ->
#         [one] one mistake
#        *[other] { $count } mistakes
#     }
# plugins-not-loaded-hint = The save from { $time } keeps running. Impulse tries again on the next save.
# plugins-log = Log
# plugins-check-folder = Check a plugin
# plugins-guide = The author's guide
# plugins-drop-detail = You see what it can do before it is installed.
# plugins-repo-add = Add a repository
# plugins-repo-add-hint = A link to it is enough
# plugins-repo-intro = A repository is a list of plugins at an address. Whoever runs it decides what it offers. Impulse reads it when it checks for updates, and keeps the last copy for when it cannot.
# plugins-repo-known = This repository is already on the list.
# plugins-repo-reread = Read again
# plugins-repo-move = Follow the new address
# plugins-repo-problem = { $entry }, line { $line }: { $why }
# plugins-repo-unread = Not read yet
# plugins-start-rest = Start the rest
# plugins-watch-access = Access you approved
# plugins-guide-hint = The parts a plugin can add, the widgets, six small examples
# plugins-publish-hint = A GitHub repository with an index.json is a repository of plugins. The guide has the file.
# plugins-check-hint = Reads the manifest and says what is wrong. Runs nothing.
# plugins-ok = Nothing to fix
# plugins-show-how = Show me how
# plugins-log-all = All
# plugins-log-warnings = Warnings
# plugins-log-errors = Errors
# plugins-log-clear = Clear
# plugins-level-info = info
# plugins-level-warn = warn
# plugins-level-error = error
# plugins-reloads = Reloads
# plugins-slowest = Slowest draw
# plugins-problems = Problems
# plugins-stay = Stay stopped
# plugins-resume = Review and go on
# plugins-browse-search = Search the repositories you have
# plugins-install-file = Install this file
# plugins-install-local = Impulse does not check for updates to a plugin from a file or folder.

# plugins-publish = Publish
# plugins-slow = { $part }, { $ms } ms of { $max }
# plugins-log-empty = No messages
# plugins-watch-ended = Stopped at { $time }

# plugins-find-copy = From the repository
# plugins-file-listed = The repositories also list a plugin with this ID. Install from there to get updates. The files may differ.
# plugins-not-installed = No changes were made.

# plugins-check-app = Check for app updates
# plugins-see-space = See what takes space
# plugins-my-draft = It is my draft
# plugins-source-stale = You see the copy from { $when }. Installing needs the site back.
# plugins-failed-update = { $version } was not installed. Your version still works.
# plugins-page-missing = This plugin is no longer listed.
# plugins-looks-short = { $count } looks
# plugins-was-starting = Was starting when Impulse closed
# plugins-next-dock = Its dock is in the overlay
# plugins-next-dock-hint = It shows over a running game, in the top right corner.
# plugins-next-panel = Its panel is on the game page
# plugins-next-panel-hint = It shows under the map, for the games it knows.
# plugins-next-status = Its line is in the status bar
# plugins-next-status-hint = It shows at the bottom, after the state.
# plugins-next-settings = Its page is in Settings
# plugins-next-settings-hint = It has a tab of its own there.
# plugins-next-maps = { $count ->
#         [one] One of your games has a map now
#        *[other] { $count } of your games have a map now
#     }
# plugins-next-map-open = Open the map of { $game }
# plugins-next-save = Save and start
# plugins-place-it = Place it
# plugins-where-empty = It has nothing to show there now.


# your-tables-change-failed = The table list could not be changed.
# your-tables-save-failed = The table list could not be saved. The changes are here until you close Impulse.
# your-tables-moved = { $count ->
#     [one] Moved one table
#    *[other] Moved { $count } tables
# }
# your-tables-held = { $name }: stop the running trainer first.
# your-tables-removed = { $name } removed from this game
# your-tables-use-many = { $name } is used now, the others wait in the game's list
# your-tables-reading = Reading
# your-tables-mods-imported = { $mods }, { $when }
# your-tables-mods-code = { $mods }, code { $code }
# your-tables-find-more = Choose from your tables
# discovery-site-unavailable = Unavailable
# discovery-site-searching = Searching…
# discovery-site-until = Busy until { $time }
# discovery-not-table = Not a table
# discovery-games = { $count ->
#     [one] One game
#    *[other] { $count } games
# }

# discovery-by = by { $author }
# discovery-not-said = Not said
# discovery-keep = Keep looking
# discovery-open-page = Open its page
# discovery-short = Search for { $name }
# discovery-dropped = A table you find in the browser can be dropped on this window.
# discovery-runs = Cheat Engine will run it with the game, hidden.
# discovery-pending = Searching, { $count } so far
# discovery-next = More files
# discovery-too-long = This name is too long. Try a shorter name.
# discovery-no-site = Nothing for this game
# discovery-stopped = Stopped
# your-tables-clear = Clear
# your-tables-actions = Actions for { $name }
# your-tables-description = Mods: { $mods }. Code: { $code }. Used by: { $usage }.
# your-tables-in-group = in { $group }
# your-tables-out-of = { $count } of { $total }
# your-tables-delete-linked = { $used ->
#     [one] One of them serves
#    *[other] { $used } of them serve
#     } { $count ->
#     [one] one game
#    *[other] { $count } games
#     }: { $games }.
# your-tables-not-changed = Not changed: { $why }
# your-tables-choose-game = Choose a game
# your-tables-in-progress = { $file }: { $stage }
# your-tables-loading = Reading { $file }…
# your-tables-deleting = Deleting tables…
# your-tables-delete-unused = None of them serve a game now.
# plugins-next-find = Find tables for a game
# plugins-see-approved = See what it could do
# plugins-turned-off = Turned off
# access-data-game = the open game
# access-data-games = your list of games
# access-data-run = session activity
# access-data-sheet = mods and collections
# access-data-values = your mod values
# access-data-map = map progress
# access-data-player = your position in the game
# access-data-settings = banner and trainer filter settings
# access-data-pins = pin activity
# access-data-table = the game name you search for
# access-data-query = your searches
# plugins-next-finder-hint = Type a game's name in the finder to look for tables.
# plugins-numbered = { $name } / { $count }
# plugins-in-place = In place
# plugins-waiting-network = { $version } is known, and waits for the network
# plugins-awaiting-review = { $name } waits for your review
# plugins-no-connections = Connects to nothing
# plugins-changed-detail = { $count } of { $total } files changed on this PC. Impulse does not run them. Your settings stay.
# plugins-watch-kept = The save from { $time } keeps running until you decide or close Impulse.
# plugins-load-failed-at = Not loaded at { $time }
# plugins-read-again = Look again
# plugins-group-removed = Access no longer requested
# plugins-new-parts = New parts
# plugins-watch-changed = Watching stopped: the draft changed
# plugins-watch-id = The draft has a different plugin ID.
