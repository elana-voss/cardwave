

## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = AI टीम
coding-open-task = कोडिंग का काम खोलें
coding-undo-all = सब वापस लें
coding-put-the-folder-back = फ़ोल्डर को टास्क से पहले जैसा कर दें?
coding-add-an-export-of = चैट को Markdown में एक्सपोर्ट करने की सुविधा जोड़ें, एक टेस्ट के साथ।
coding-c-users-you-projects =
    { $system ->
        [linux] /home/aap/Projects/app
       *[other] C:\Users\aap\Projects\app
    }
coding-start-a-coding-task = कोडिंग टास्क शुरू करें
coding-start = शुरू करें
coding-goal = लक्ष्य
coding-a-checkpoint-is-kept = Cardwave हर कदम से पहले फ़ोल्डर की एक कॉपी रखता है, ताकि हर कदम वापस लिया जा सके।

## composer (chat/composer.ts)

composer-whoever-is-named-replies = जिसका नाम लिया जाए, उसका जवाब
composer-the-character-named-in = सबसे नए मैसेज में जिस किरदार का नाम है, उसका जवाब आता है; जहाँ कोई नाम नहीं, वहाँ बाकी में से किसी एक का, संयोग से।
composer-each-replies-in-turn = बारी-बारी से जवाब
composer-the-characters-reply-one = किरदारों के जवाब एक के बाद एक आते हैं, उसी क्रम में जिसमें साइड पैनल उन्हें दिखाता है।
composer-a-random-one-replies = किसी एक का जवाब, संयोग से
composer-one-of-the-characters = किरदारों में से किसी एक का जवाब संयोग से आता है, पर उसका नहीं जिसका जवाब पिछली बार आया था।
composer-keep-replying-by-themselves = किरदार अपने आप बात करते रहें
composer-write-for-me = मेरे लिए लिखें
composer-uses-what-you-typed = AI आपका मैसेज लिखता है; आपने जो टाइप किया है, वह उसे दिशा देता है और भेजा नहीं जाता।
composer-improve = मेरा मैसेज बेहतर करें
composer-rewrites-what-you-typed = आपने जो टाइप किया है, उसे दोबारा लिखता है
composer-attach-picture-or-document = तस्वीर या डॉक्यूमेंट जोड़ें
composer-ai-draws-a-picture = AI चैट के लिए एक तस्वीर बनाता है; आपने जो टाइप किया है, वह उसे दिशा देता है
composer-joins-this-chat = एक और किरदार इस चैट में शामिल होता है
composer-add-or-write = अटैच करें, या AI से लिखवाएँ
composer-message = मैसेज
composer-send = भेजें
composer-writing-your-message = आपका मैसेज लिखा जा रहा है…
composer-who-replies = जवाब किसका: { $says }
composer-writes-every-reply = हर जवाब { $name } की ओर से।
composer-who-replies-group = कौन जवाब देता है
composer-joined-the-chat = { $name } चैट में शामिल।
composer-message-improved = मैसेज बेहतर किया गया।
composer-message-written-for-you = आपके लिए मैसेज लिखा गया।
composer-message-2 = { $whom } को मैसेज करें
composer-replies = { $name } की ओर से
composer-remove-the-quote = उद्धरण हटाएँ
composer-write-a-message-to-go = उद्धरण के साथ भेजने के लिए संदेश लिखें

## dictate (chat/dictate.ts)

dictate-dictate = बोलकर लिखें
mic-none = कोई माइक्रोफ़ोन नहीं मिला: एक लगाएँ, फिर दोबारा कोशिश करें।
mic-not-allowed-desktop = Cardwave माइक्रोफ़ोन इस्तेमाल नहीं कर सकता: अपने कंप्यूटर की प्राइवेसी सेटिंग्स में Microphone के नीचे इसकी अनुमति दें।
mic-not-allowed-browser = यह पेज माइक्रोफ़ोन इस्तेमाल नहीं कर सकता: ब्राउज़र की इस साइट की सेटिंग्स में इसकी अनुमति दें।
mic-not-started = माइक्रोफ़ोन शुरू नहीं हो सका: उसे इस्तेमाल कर रहा कोई दूसरा प्रोग्राम बंद करें, फिर दोबारा कोशिश करें।
mic-not-offered = इस पते पर ब्राउज़र कोई माइक्रोफ़ोन नहीं देता: जिस कंप्यूटर पर Cardwave चलता है, उस पर माइक्रोफ़ोन इस्तेमाल करें।
dictate-dictation-failed = डिक्टेशन नहीं हो सका: { $reason }। फिर से कोशिश करें।
dictate-writing-what-was-said = जो कहा गया, वह लिखा जा रहा है…
dictate-nothing-was-heard = कुछ सुनाई नहीं दिया।
dictate-stop-dictating = वॉइस टाइपिंग रोकें

## header (chat/header.ts)

header-chat-title = चैट का शीर्षक
header-the-title-was-not = टाइटल सेव नहीं हुआ: { $reason }। फिर से कोशिश करें।
header-automatic = अपने-आप
header-automatic-sub = आप जो लिखते हैं, उससे नीचे दिए मोड में से एक चुनता है
header-new-chat-with-these = इन किरदारों के साथ नई चैट
header-new-chat-with = { $name } के साथ नई चैट
header-add-to-favourites = पसंदीदा में जोड़ें
header-remove-from-favourites = पसंदीदा से हटाएं
header-chat-options = चैट के विकल्प
header-with = { $join } के साथ

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = आप
messages-writing = लिखा जा रहा है…
messages-message-and-the-after = मैसेज और उसके बाद के { $after } मिटा दिए गए।
messages-message-deleted = मैसेज हटा दिया गया।
messages-branch-from-here = यहाँ से दूसरा रास्ता आज़माएँ
messages-edit-message = मैसेज एडिट करें
messages-quote = उद्धृत करें
messages-stop-reading = पढ़ना रोकें
messages-read-aloud = पढ़कर सुनाएँ
messages-message-options = मैसेज के विकल्प
messages-previous-version = पिछला वर्ज़न
messages-next-version = अगला वर्ज़न
messages-write-again = फिर से लिखें
messages-continue-reply = यह जवाब आगे लिखें
messages-version-of = { $count } में से संस्करण { $at }
messages-delete-versions = हटाएँ, सभी संस्करणों के साथ ({ $count })
messages-delete-version = यह संस्करण हटाएँ
messages-continue-uses-what-you = यह जवाब आगे बढ़ाएँ · फ़ील्ड के शब्द इसे दिशा देते हैं
messages-generate-reply = जवाब बनाएँ

## narration (narration.ts)

narration-show-pictures-from-the = वेब से तस्वीरें दिखाएँ
narration-a-picture-from-another = किसी दूसरी वेबसाइट की तस्वीर छिपी है: उसे लोड करने से उस वेबसाइट को पता चल जाता है कि चैट खोली गई।
narration-you-can-change-this = इसे आप कभी भी सेटिंग्स › दिखावट में बदल सकते हैं।

## panel (chat/panel.ts)

panel-in-trash = { " " }(ट्रैश में)
panel-remove-from-this-chat = इस चैट से हटाएँ
panel-chat-details = चैट का ब्योरा
panel-in-trash-locked = ट्रैश में: इसे बदलने के लिए चैट वापस लाएँ।
nodes-part = कहानी निर्देशक
nodes-dial = तीव्रता
nodes-dial-off = बंद
nodes-dial-gentle = हल्का
nodes-dial-balanced = संतुलित
nodes-dial-bold = साहसी
nodes-dial-total-chaos = पूरी अराजकता
nodes-rhythm = यह कितनी बार चलता है
nodes-rhythm-every1 = हर जवाब पर
nodes-rhythm-every2 = हर दूसरे जवाब पर
nodes-rhythm-every3 = हर तीसरे जवाब पर
nodes-rhythm-every5 = हर पाँचवें जवाब पर
nodes-show = दिखाएँ कि यह क्या करता है
nodes-none = अभी कहानी निर्देशक की कोई स्थिति नहीं: अगला जवाब इसे बनाएगा।
nodes-turn = बारी { $turn }
nodes-goal = लक्ष्य: { $goal }
nodes-phase = चरण: { $phase }
nodes-scene = दृश्य: { $place }, { $time }; मौजूद: { $present }
nodes-characters = पात्र
nodes-pool = पूल
nodes-node = { $kind } · संभावना { $chance } · प्रतीक्षा { $wait } · अवधि { $lifetime } · शांत तक { $quiet }
nodes-holds = अभी लागू
nodes-holds-not = लागू नहीं
nodes-record = वह बारी
nodes-roll = संभावना पर पासा { $likelihood } (दर { $rate }, दबाव { $pressure }): { $won ->
    [yes] जीता
    [no] हारा
   *[other] { $won }
}
nodes-roll-second = संभावना पर दूसरा पासा { $likelihood }: { $won ->
    [yes] जीता
    [no] हारा
   *[other] { $won }
}
nodes-ready = तैयार: { $nodes }
nodes-ready-none = तैयार: कोई नहीं
nodes-drawn = चुना गया: { $node }
nodes-drawn-none = चुना गया: कोई नहीं
nodes-fired = चले: { $nodes }
nodes-effects = { $node } ने बदला: { $changes }
nodes-effects-none = { $node } ने कुछ नहीं बदला
nodes-effect-know = जानता है { $topic }: { $value } (निश्चितता { $sure })
nodes-effect-flag = फ़्लैग { $name }: { $value }
nodes-effect-event = घटना लॉग: { $line }
nodes-effect-goal = लक्ष्य: { $goal }
nodes-effect-phase = चरण: { $phase }
nodes-effect-scene = दृश्य बदलता है
nodes-phase-ended = चरण समाप्त हुआ
nodes-scene-ended = दृश्य बदल गया
nodes-follow-ups = आगे के नोड जुड़े: { $nodes }
nodes-pushed-out = बाहर किए गए: { $nodes }
nodes-not-applied = लागू नहीं हुआ: { $changes }
nodes-dropped-no-character = { $character } चैट में नहीं है
nodes-dropped-locked = { $emotion } पर रोक है
nodes-dropped-flags-full = फ़्लैग { $name }: नए फ़्लैग की जगह नहीं
nodes-block = भेजा गया ब्लॉक
nodes-block-none = कोई नहीं भेजा गया
nodes-answer = निर्देशक का जवाब
nodes-not-due = इस बारी में नहीं चलना था
nodes-setup-run = शुरुआती तैयारी का चलना
nodes-outcome = { $outcome ->
    [ran] यह चला
    [failed] विफल: कॉल विफल रही
    [timed_out] विफल: समय समाप्त हुआ
    [unreadable] विफल: इसका जवाब पढ़ा नहीं जा सका
    [cut] विफल: इसका जवाब कट गया
    [played_again] फिर से चलाया: रखा गया जवाब
   *[other] { $outcome }
}
nodes-unread = यह क्यों पढ़ा नहीं जा सका: { $why ->
    [no_object] इसमें कोई JSON ऑब्जेक्ट नहीं
    [not_json] इसका ऑब्जेक्ट मान्य JSON नहीं
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] सुधारा
    [refused] अस्वीकृत
    [dropped] छोड़ा
    [cut] छोटा किया
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] किसी उत्तर में यह भाग नहीं होता
    [not_a_list] सूची नहीं
    [not_a_text] पाठ नहीं
    [not_true_or_false] न सही न गलत
    [not_an_object] ऑब्जेक्ट नहीं
    [unreadable] इसका रूप पढ़ा नहीं जा सका
    [not_a_phase] चरण नहीं
    [not_a_time_of_day] दिन का समय नहीं
    [not_in_pool] पूल के किसी नोड का यह नाम नहीं
    [no_text] इसमें पाठ नहीं है
    [condition_not_a_text] इसकी शर्त पाठ नहीं है
    [not_a_value] ऐसा मान नहीं जिसे नोड बदल सके
    [not_a_flag] चैट या किसी पात्र का फ़्लैग नहीं
    [unknown_name] यह ऐसा कुछ बताता है जिसे कोई शर्त पढ़ नहीं सकती
    [no_character] यह ऐसे पात्र का नाम लेता है जो चैट में नहीं है
    [bad_name] नाम बहुत लंबा या अक्षर, अंक और अंडरस्कोर के अलावा चिह्नों वाला
    [condition_unreadable] इसकी शर्त पढ़ी नहीं जा सकी
    [usual_taken] पढ़ा नहीं जा सका: सामान्य मान लिया गया
    [limited] निकटतम सीमा पर रखा गया, या किसी नियम से बढ़ाया गया
    [unknown_word] ऐसा शब्द जो इसके शब्दों में नहीं: सामान्य मान लिया गया
    [name_missing_or_taken] इसका नाम नहीं था या पहले से था: एक नाम दिया गया
    [scene_change_at_gentle] दृश्य का बदलाव, { nodes-dial-gentle } पर छोड़ा गया
    [over_follow_ups] एक नोड में आगे के नोड की सीमा से अधिक
    [follow_up_of_follow_up] आगे के नोड के अपने आगे के नोड के नीचे का आगे का नोड
    [wrong_type] गलत प्रकार का प्रभाव
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] मान्य नोड संख्या से अधिक
    [over_drop] हटाने के नामों की सीमा से अधिक
    [not_asked] इस बार नहीं माँगा गया
    [quoted] इसमें उद्धरण चिह्न था
    [line_too_soon] पिछली दो बारियों में से एक में पंक्ति दिखाई गई थी
    [repeated] हटाने का नाम फिर से दिया गया
   *[other] { $why }
}
nodes-no-answer = कोई नहीं रखा गया
nodes-start-over = फिर से शुरू करें
nodes-start-over-ask = इस चैट की हर शाखा में कहानी निर्देशक की स्थिति मिटाएँ? इसे पूर्ववत नहीं किया जा सकता।
panel-as-an-assistant = सहायक के रूप में व्यक्तित्व
panel-kept-with-the-character = किरदार के साथ रखा जाता है, इस किरदार के साथ हर चैट के लिए।
panel-memory = याद
panel-move-up = ऊपर ले जाएँ
panel-move-down = नीचे ले जाएँ
panel-in-speaking-order = बोलने के क्रम में
panel-options-for = { $name } के विकल्प
panel-user = { card-user-stand-in }
panel-new-persona = नया पर्सोना…
panel-not-used-this-model = इस्तेमाल नहीं होता: यह मॉडल जवाब की लंबाई खुद तय करता है
panel-not-used-while-a = जब तक AI टूल इस्तेमाल करता है, इस्तेमाल नहीं होता
panel-very-short = बहुत छोटा
panel-short = छोटा
panel-medium = मध्यम
panel-long = लंबा
panel-very-long = बहुत लंबा
panel-pause-between-replies = जवाबों के बीच रुकना
panel-seconds-when-they-reply = सेकंड में; सिर्फ़ तब जब किरदार अपने आप बात करते हैं
panel-replies-in-a-row = लगातार जवाब
panel-by-themselves-then-they = अपने-आप, फिर जवाब रुक जाते हैं
panel-reply-length = जवाब की लंबाई
panel-small-tools-then-kept = AI चीज़ें खोजने या हिसाब लगाने के लिए खुद छोटे प्रोग्राम लिख सकता है; वे हर चैट में काम आते रहते हैं
panel-the-characters-bring-none = किरदार कोई लोरबुक साथ नहीं लाते।
panel-restore = रीस्टोर करें
panel-put-back-2 = { $name } को वापस रखें
panel-left-out = इस चैट में इस्तेमाल नहीं
panel-in-trash-2 = ट्रैश में
panel-used-in-last-reply = पिछले जवाब में इस्तेमाल हुआ
panel-used-in-this-reply = इस जवाब में इस्तेमाल हुआ
panel-memorized-from-last-reply = पिछले जवाब से याद रखा गया
panel-memorized-from-this-reply = इस जवाब से याद रखा गया
panel-tools-used = इस्तेमाल किए गए टूल
panel-lorebook-entries = लोरबुक की एंट्रियाँ
panel-memories = यादें
panel-group-count = { $name } · { $count }
panel-show-all = सब दिखाएँ
panel-show-fewer = कम दिखाएँ
panel-call-not-allowed = अनुमति नहीं
panel-call-failed = विफल
panel-call-stopped = रोका गया
panel-tool-dice = पासे
panel-tool-names = नए किरदार का नाम
panel-tool-web-search = वेब खोज
panel-tool-read-web-page = वेब पेज
panel-tool-list-files = फ़ाइलों की सूची
panel-tool-read-file = फ़ाइल पढ़ना
panel-tool-write-file = फ़ाइल लिखना
panel-tool-run-command = कमांड चलाना
panel-tool-coding-task = कोडिंग कार्य
panel-tool-make-picture = तस्वीर बनाना
panel-tool-make-tool = टूल बनाना
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Cardwave सहायता
panel-this-character-has-no = इस किरदार की कोई तस्वीर नहीं है।
panel-show-portrait = किरदार की तस्वीर दिखाएँ
panel-add-lorebook-to-chat = इस चैट में लोरबुक जोड़ें
panel-portrait-beside = चैट के बगल में
panel-remove-from-this-chat-2 = { $name } को इस चैट से हटाएँ
panel-remove-lorebook-from-this = लोरबुक { $name } को इस चैट से हटाएँ

## pictures (chat/pictures.ts)

pictures-open-the-picture = तस्वीर खोलें
pictures-change-prompt = विवरण बदलें
pictures-save-picture = तस्वीर सेव करें
pictures-picture-options = तस्वीर के विकल्प
pictures-prompt = विवरण
pictures-make-again = फिर से बनाएँ

## split (chat/split.ts)

split-open-card-page = किरदार का पेज खोलें
split-hide-card-editor = किरदार का पेज छिपाएँ
split-card-editor = किरदार का पेज
split-changes-are-used-from = बदलाव अगले जवाब से लागू होते हैं
split-this-card-is-in = यह किरदार ट्रैश में है।

## stats (chat/stats.ts)

stats-chat-history = पहले के मैसेज
stats-story-director = कहानी निर्देशक
stats-reply-statistics = इस जवाब के बारे में
stats-context-used = AI जितना पढ़ सकता है, उसमें से कितना इस्तेमाल हुआ
stats-sent-to-the-ai = AI को भेजा गया · { $count } टोकन
stats-in-all = कुल { $seconds }
stats-to-the-first-word = पहले शब्द तक { $seconds } · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = { $asked } जवाबों के बाद किरदार रुक गए।
talk-go-on = जारी रखें

## title (chat-title.ts)

title-new-chat = नई चैट

## chat (companion/chat.ts)

chat-open-in-cardwave = Cardwave में खोलें
chat-compact-chat = अपने साथी से चैट करें
chat-read-replies-aloud = जवाब पढ़कर सुनाएँ
chat-reading-start = पिछले संदेश अब AI को नहीं भेजे जाते
chat-no-voice = कोई आवाज़ सेट नहीं है: सेटिंग्स › आवाज़ें में एक चुनें
chat-the-card-has-no = इस कार्ड में चैट करने के लिए कोई किरदार नहीं है। „किरदार बदलें“ से कोई दूसरा चुनें।
chat-message = { $name } को मैसेज करें

## main (companion/main.ts)

main-open-chat = चैट खोलें
main-figure-hint = चैट के लिए डबल-क्लिक करें, और विकल्पों के लिए राइट-क्लिक करें
main-walk-around = घूमें-फिरें
main-sit-still = एक जगह बैठें
main-change-character = किरदार बदलें
main-hide-until-tomorrow = कल तक छिपाएँ
main-quit-companion = साथी बंद करें

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = इस कंप्यूटर पर फ़ोल्डर

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = सारे बदलाव रखें
dom-chosen-by-you = आपने चुना
dom-address-copied = पता कॉपी किया गया।
dom-the-browser-did-not = यहाँ कॉपी करने की अनुमति नहीं थी; टेक्स्ट चुनें और Ctrl+C दबाएँ

## edit-form (edit-form.ts)

edit-form-from-to = { $least } से { $most } तक
edit-form-a-whole-number-from = { $least } से कोई पूर्ण संख्या

## load (figures/load.ts)

load-this-figure-has-no = Cardwave इस फ़िगर को हिला नहीं सकता। Mixamo, VRChat, Unity या Ready Player Me के लिए बने फ़िगर हिल सकते हैं।

## format (format.ts)

format-today = आज
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = कल
format-kb = { $kb } KB
format-seconds = { $seconds } सेकंड

## downloaded (models/downloaded.ts)

downloaded-set-up = सेट अप करें
downloaded-text = { $toLowerCase }: { $action }
downloaded-local = इस कंप्यूटर पर

## fit-models (models/fit-models.ts)

fit-models-cancel = { $name } रद्द करें
fit-models-download = { $name } डाउनलोड करें
fit-models-model-menu-delete = मॉडल मेन्यू: { $name } हटाएँ
fit-models-delete-this-model = यह मॉडल इस कंप्यूटर से हटाएँ? इससे { $size } खाली होगा।
fit-models-gb-of-memory = { $round } GB RAM · { $folder }
fit-models-downloading = { $fits } · डाउनलोड हो रहा है { $percent }%
fit-models-downloaded = { $fits } · डाउनलोड हो गया
fit-models-model-deleted = मॉडल “{ $name }” हटा दिया गया।

## images-setup (models/images-setup.ts)

images-setup-image-model = इमेज मॉडल
images-not-set-up = आपके किरदारों की तस्वीरें · सेट नहीं

## kinds (models/kinds.ts)

kinds-chat-model = चैट मॉडल
kinds-models-from-all-your = आपके सभी प्रोवाइडर के वे मॉडल जो टेक्स्ट लिखते हैं। आप जो चुनें वही चैट लिखता है, चाहे वह किसी भी प्रोवाइडर का हो।
kinds-models-from-all-your-2 = आपके सभी प्रोवाइडर के वे मॉडल जो टेक्स्ट लिखते हैं। आप जो चुनें वही सहायक मॉडल है, चाहे वह किसी भी प्रोवाइडर का हो।
kinds-models-from-all-your-edits = आपके सभी प्रोवाइडर के वे मॉडल जो टेक्स्ट लिखते हैं। आप जो चुनें वही संपादन मॉडल है, चाहे वह किसी भी प्रोवाइडर का हो।
kinds-images-model = इमेज मॉडल
kinds-models-from-all-your-3 = आपके सभी प्रोवाइडर के वे मॉडल जो तस्वीरें बनाते हैं। आप जो चुनें वही तस्वीरें बनाता है, चाहे वह किसी भी प्रोवाइडर का हो।
kinds-search-model = सर्च मॉडल
kinds-models-on-this-computer = इस कंप्यूटर के और आपके सभी प्रोवाइडर के वे मॉडल जो टेक्स्ट को उसके अर्थ से ढूंढते हैं। आप जो चुनें वही खोज करता है, चाहे वह कहीं से भी हो।
kinds-models-on-this-computer-2 = इस कंप्यूटर के और आपके सभी प्रोवाइडर के वे मॉडल जो संदेश पढ़कर सुनाते हैं। आप जो चुनें वही संदेश पढ़ता है, चाहे वह कहीं से भी हो।
kinds-loading-models = मॉडल लोड हो रहे हैं…
kinds-couldnt-load-the-models = मॉडल लोड नहीं हो पाए।
kinds-search-the-models = मॉडल खोजें
kinds-use-this-model = यह मॉडल इस्तेमाल करें
kinds-model = मॉडल
kinds-type-unknown = पता नहीं कि यह ऐसा कर सकता है या नहीं
kinds-this-computer = इस कंप्यूटर पर एक प्रोग्राम
kinds-asking-the-provider = प्रोवाइडर से पूछा जा रहा है…
kinds-own-on-this-computer = { $own } · इस कंप्यूटर पर
kinds-none-of-the-kind = आपके किसी भी प्रोवाइडर के पास ऐसा मॉडल नहीं है जो यह कर सके।

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = जब तक आप दूसरी न चुनें, इस कंप्यूटर वाली
language-line-follows-the-app = जब तक आप न बदलें, ऐप की भाषा के साथ चलती है

## models-group (models/models-group.ts)

models-group-not-configured = सेट नहीं है
models-group-no-longer-offered = आपका प्रदाता अब यह मॉडल नहीं देता: कोई दूसरा चुनें।

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = एक कुंजी सेव है
provider-form-asking-the-provider-for = प्रोवाइडर से उसके मॉडल पूछे जा रहे हैं…
provider-form-the-provider-lists-no = प्रोवाइडर कोई मॉडल नहीं बताता। मॉडल का नाम ठीक वैसे ही टाइप करें जैसे प्रोवाइडर की साइट पर लिखा है।
provider-form-no-image-models = प्रोवाइडर कोई ऐसा मॉडल नहीं बताता जो तस्वीरें बनाता हो। मॉडल का नाम ठीक वैसे ही टाइप करें जैसे प्रोवाइडर की साइट पर लिखा है।
provider-form-text = { $what }: { $action }
provider-form-test-passed = { " " }· टेस्ट सफल
provider-form-testing = { " " }· टेस्ट हो रहा है…
provider-form-is-saved = ····{ $key_end } सेव है
provider-form-or-type-the-models = { $listedCount }{ $have }। या मॉडल का नाम ठीक वैसे ही टाइप करें जैसे प्रोवाइडर की साइट पर लिखा है।
provider-form-test-failed = टेस्ट विफल रहा: { $failed }। कुंजी और पता जांचें।
provider-form-test-failed-own = टेस्ट विफल रहा: { $failed }। कोई दूसरा मॉडल चुनें, या इसे दोबारा डाउनलोड करें।

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = डाउनलोड नहीं किया गया
search-setup-ready = तैयार
search-setup-on-this-computer-download = { $name } · इस कंप्यूटर पर · { $bytes } डाउनलोड
search-setup-the-librarys-search-then = तब लाइब्रेरी की खोज किरदारों को सिर्फ़ उनके शब्दों से नहीं, बल्कि वे किस बारे में हैं, उससे भी ढूँढती है।
search-setup-reading-left = { " " }· पढ़ा जा रहा है, { $left } बाकी
search-setup-reading-left-2 = पढ़ा जा रहा है · { $left } बाकी

## find (shell/find.ts)

find-pages = पेज
find-messages = मैसेज
find-page = पेज

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = “{ $asked }” के लिए कुछ नहीं मिला।
search-panel-show-all = सभी { $count } दिखाएँ
search-panel-open-in-a-new = नए टैब में खोलें
search-panel-what = किरदार, चैट और उनके मैसेज, लोरबुक, यादें, डॉक्यूमेंट और पेज

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = आपका अगला मैसेज निशान लगे मैसेज से दूसरा रास्ता आज़माता है।{ " " }
chat-this-chat-is-in = यह चैट ट्रैश में है। आगे लिखने के लिए इसे वापस लाएँ।
chat-hide-side-panel = साइड पैनल छिपाएँ
chat-show-side-panel = साइड पैनल दिखाएँ
chat-show-card-editor = किरदार का पेज दिखाएँ
chat-set-up-a-model = मॉडल सेट अप करें
chat-the-characters-keep-replying = किरदार अपने-आप जवाब देते जा रहे हैं: { $talk_replies } में से { $asked } जवाब।{ " " }

## chats (views/chats.ts)

chats-last-message = आख़िरी मैसेज
chats-date-started = शुरू होने की तारीख़
chats-no-chats-yet = अभी कोई चैट नहीं।
chats-search-chats = चैट खोजें
chats-couldnt-load = आपकी चैट लोड नहीं हो सकीं।
chats-chat-character-or-card = चैट या किरदार खोजें
chats-with = { $others } के साथ
chats-from = किरदार में { $join } नाम से
chats-select = चुनें
chats-select-chats = चैट चुनें
chats-selected = { $count ->
    [one] { $count } चुनी गई
   *[other] { $count } चुनी गईं
}
chats-select-all = सभी चुनें
chats-select-none = कोई न चुनें
chats-select-first = पहले कोई चैट चुनें
chats-done-archived = { $count ->
    [one] { $count } चैट आर्काइव की गई।
   *[other] { $count } चैट आर्काइव की गईं।
}
chats-done-unarchived = { $count ->
    [one] { $count } चैट आर्काइव से निकाली गई।
   *[other] { $count } चैट आर्काइव से निकाली गईं।
}
chats-done-trashed = { $count ->
    [one] { $count } चैट ट्रैश में भेज दी गई।
   *[other] { $count } चैट ट्रैश में भेज दी गईं।
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = वापस लेने के बिंदु
coding-task-put-the-folder-back = फ़ोल्डर को वापस इस स्थिति में लाएँ: { $toLowerCase }?
coding-task-none-yet = अभी कोई नहीं
coding-task-changed-files = बदली गई फ़ाइलें
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · { $team } टीम · { $format } को शुरू ·{ " " }
coding-task-steps = चरण
coding-task-undone = { $detail } · वापस लिया गया

## documents (views/documents.ts)

documents-no-documents-yet-a = अभी कोई दस्तावेज़ नहीं। यहाँ एक जोड़ें, या किसी चैट में एक अटैच करें।
documents-needs-an-owner = दस्तावेज़ किसी किरदार या चैट का होता है। पहले उनमें से एक बनाएँ।
documents-what-they-are = AI जवाब देते समय ये फ़ाइलें पढ़ता है: किसी किरदार की उसके साथ हर चैट में, किसी चैट की उसी चैट में।
documents-found-by-meaning-once = सर्च सेट अप होने पर AI सही हिस्से अर्थ से ढूँढता है।
documents-set-up-search = सेटिंग्स में सर्च सेट अप करें
documents-no-document-found = कोई डॉक्यूमेंट नहीं मिला।
documents-search-documents = डॉक्यूमेंट खोजें
documents-name-chat-or-character = नाम, चैट या किरदार
documents-document-deleted = डॉक्यूमेंट हटा दिया गया।
documents-for-the-character = किरदार के लिए:{ " " }
documents-for-the-chat = चैट के लिए:{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = अभी कोई याद नहीं।
memories-come-from-chats = यादें आपकी चैट से बनती हैं: हर 20 मैसेज पर Cardwave वह रखता है जो हर किरदार को याद रखना चाहिए। आप उन्हें यहाँ बदल या मिटा सकते हैं।
memories-no-memory-found = कोई याद नहीं मिली।
memories-search-memories = यादें खोजें
memories-text-chat-or-character = टेक्स्ट, चैट या किरदार
memories-known-by = किसे पता है
memories-known-by-hint = चैट में किसे यह पता है और कौन इसका ज़िक्र कर सकता है।
memories-you = आप
memories-you-alone = आप
memories-edit-memory = याद एडिट करें
memories-memory-deleted = याद हटा दी गई।
memories-from-the-chat = { " " }· चैट से:{ " " }
memories-from-your-chat-with = { " " }· इनके साथ आपकी चैट से:{ " " }
memories-because = क्योंकि { $end }
memories-so = इसलिए { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · इस कंप्यूटर के ग्राफ़िक्स कार्ड पर · { $bytes }
dictation-setup-the-microphone-beside-the = फिर मैसेज फ़ील्ड के पास वाला माइक्रोफ़ोन आपकी कही बात लिखता है, हिंदी, अंग्रेज़ी और दूसरी भाषाओं में। आपकी कही बात इसी कंप्यूटर पर रहती है।

## make-voice (voice/make-voice.ts)

make-voice-my-voice = मेरी आवाज़
make-voice-make-voice = आवाज़ बनाएँ
make-voice-choose-a-file = फ़ाइल चुनें
make-voice-record = रिकॉर्ड करें
make-voice-play-back = चलाकर सुनें
make-voice-record-again = फिर से रिकॉर्ड करें
make-voice-the-recording-is-too = रिकॉर्डिंग बहुत छोटी है: कम से कम { $SHORTEST } सेकंड।
make-voice-cardwave-cant-read-choose = Cardwave “{ $name }” नहीं पढ़ सकता। कोई WAV या MP3 फ़ाइल चुनें।
make-voice-recording = रिकॉर्डिंग
make-voice-a-short-recording-of = एक व्यक्ति के साफ़ बोलने की छोटी रिकॉर्डिंग: 10 से { $LONGEST } सेकंड। WAV या MP3।
make-voice-consent = सिर्फ़ अपनी आवाज़ इस्तेमाल करें, या किसी ऐसे व्यक्ति की जिसने उसकी नकल बनाने की साफ़ अनुमति दी हो।
make-voice-give-the-voice-a = आवाज़ को एक नाम दें।

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = आपकी रिकॉर्डिंग से बनी
voice-setup-on-this-computer-download = इस कंप्यूटर पर · { $bytes } डाउनलोड
voice-setup-play-a-sample-of = { $name } का नमूना चलाएँ
voice-setup-stop-the-sample-of = { $name } का नमूना रोकें
voice-setup-messages-are-read-aloud = मैसेज अंग्रेज़ी में, इसी कंप्यूटर पर पढ़कर सुनाए जाते हैं।
voice-setup-use-this-voice = यह आवाज़ इस्तेमाल करें
voice-setup-hello-im-this-is = नमस्ते, मैं { $name } हूँ। पढ़कर सुनाए जाने पर आपके मैसेज ऐसे सुनाई देते हैं।

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = आवाज़ ने जवाब देना बंद कर दिया। फिर से कोशिश करें, या सेटिंग्स › आवाज़ें में कोई दूसरी आवाज़ चुनें।
voice-this-window-cannot-play = यह विंडो आवाज़ नहीं चला सकती: { $reason }। इस डिवाइस का साउंड आउटपुट जाँचें।

## Written by hand: plurals, conditions and numbers

client-backup-failed = बैकअप नहीं बन सका। जाँचें कि फ़ोल्डर में लिखा जा सकता है, फिर से कोशिश करें।
composer-tokens-of = { NUMBER($size, useGrouping: "auto") } में से { NUMBER($used, useGrouping: "auto") } टोकन
header-chat = चैट
header-chat-archived = चैट आर्काइव की गई।
header-chat-unarchived = चैट आर्काइव से वापस आ गई।
messages-tokens = { $count ->
    [one] { $count } टोकन
   *[other] { NUMBER($count, useGrouping: "auto") } टोकन
  }
dom-texts-changed-by-ai = { $count ->
    [one] AI ने { $count } टेक्स्ट बदला
   *[other] AI ने { $count } टेक्स्ट बदले
  }
format-days-ago = { $count ->
    [one] { $count } दिन पहले
   *[other] { $count } दिन पहले
  }
format-weeks-ago = { $count ->
    [one] { $count } हफ़्ता पहले
   *[other] { $count } हफ़्ते पहले
  }
format-months-ago = { $count ->
    [one] { $count } महीना पहले
   *[other] { $count } महीने पहले
  }
format-years-ago = { $count ->
    [one] { $count } साल पहले
   *[other] { $count } साल पहले
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = इस कंप्यूटर पर चलता है
fit-models-too-large = इस कंप्यूटर के लिए बहुत बड़ा
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · { $kinds } के लिए इस्तेमाल
provider-form-models = { $count ->
    [one] { $count } मॉडल
   *[other] { NUMBER($count, useGrouping: "auto") } मॉडल
  }
provider-form-listed = { $count ->
    [one] { $count } मॉडल
   *[other] { NUMBER($count, useGrouping: "auto") } मॉडल
  } की सूची मिली
provider-form-listed-not-all = { $count ->
    [one] { $count } मॉडल
   *[other] { NUMBER($count, useGrouping: "auto") } मॉडल
  } की सूची मिली; बाकी लोड नहीं हो पाए
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } में “{ $part }” है
coding-task-verdict-passed = ऑडिटर का फ़ैसला: पास
coding-task-verdict-not-passed = ऑडिटर का फ़ैसला: पास नहीं
documents-words = { $count ->
    [one] { $count } शब्द
   *[other] { NUMBER($count, useGrouping: "auto") } शब्द
  }
memories-known-by-everyone = सबको पता है
memories-known-by-these = { $names } को पता है
memories-known-by-nobody = किसी को पता नहीं
lore-tools-entries-changed-by-ai = { $count ->
    [one] AI ने { $count } एंट्री बदली
   *[other] AI ने { $count } एंट्रियाँ बदलीं
  }
coding-failed-with-error = विफल: { $error }
coding-planner-doing = प्लानर: { $what }
coding-step-doing = चरण { $begun } / { $planned } · { $who }: { $what }
coding-worker = वर्कर { $number }
coding-plans = चरणों की योजना बनाता है
coding-planned = { $steps ->
    [one] { $steps } चरण की योजना बनी
   *[other] { $steps } चरणों की योजना बनी
  }
coding-fixes = ऑडिटर को जो मिला, उसे ठीक करता है
coding-checks-step = चरण { $step } जाँचता है
coding-checks-all = हर कदम जाँचता है और टेस्ट चलाता है
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = योजना दिखाएँ
coding-before-step = चरण { $step } से पहले
coding-before-fix = सुधार से पहले
coding-looking-at-folder = फ़ोल्डर देख रहा है
coding-looking-at = { $target } देख रहा है
coding-reading = { $target } पढ़ रहा है
coding-writing = { $target } लिख रहा है
coding-running-command = चला रहा है: { $target }
coding-installing = इंस्टॉल कर रहा है: { $target }
coding-searching-web = वेब पर खोज रहा है: { $target }
coding-files = { $files ->
    [one] { $files } फ़ाइल
   *[other] { $files } फ़ाइलें
  }
coding-no-files-changed = कोई फ़ाइल नहीं बदली
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (जवाब मॉडल की लंबाई की सीमा तक पहुँच गया।)
coding-output-plan = योजना:
coding-output-tests = टेस्ट: { $command }
coding-output-refused = आपने इसकी अनुमति नहीं दी।
coding-output-cut-text = … ({ $whole } में से { $kept } अक्षरों पर काटा गया)
coding-output-empty-folder = फ़ोल्डर खाली है।
coding-output-more = [{ $more } और]
coding-output-wrote = { $path } में { $size } लिखा गया।
coding-output-no-results = “{ $query }” के लिए कोई नतीजा नहीं।
coding-output-exit-code = एग्ज़िट कोड { $code }।
coding-output-stopped-after = { $seconds } सेकंड बाद रोका गया।
coding-output-drive-refused = (सैंडबॉक्स किसी भी कमांड को ड्राइव पढ़ने नहीं देता।)
messages-copy-refused = यहाँ कॉपी करने की अनुमति नहीं थी; टेक्स्ट चुनें और Ctrl+C दबाएँ
panel-book-persona = पर्सोना
panel-book-every-chat = हर चैट
stats-model = मॉडल
stats-response-time = जवाब का समय
stats-context = कॉन्टेक्स्ट
stats-context-says = { $size } में से { $used } टोकन इस्तेमाल · { $free } खाली
documents-the-chat = चैट
models-download-recommended = किरदारों को उनके विषय से ढूँढता है · { $size } डाउनलोड · सुझाया गया
search-model-name = किरदारों को उनके विषय से ढूँढता है
models-downloading = { $name } · डाउनलोड हो रहा है { $percent }%
models-on-this-computer = { $name } · यह कंप्यूटर{ $reading }
voice-setup-voice-download = जवाब पढ़कर सुनाता है · { $name } ({ $about }) · { $size } डाउनलोड
voice-setup-downloading = डाउनलोड हो रहा है { $percent }%
panel-persona-default = नई चैट के लिए
panel-prompt-about = AI को क्या दिया जाता है, और किस क्रम में
panel-prompt-cards = { $name } (कार्ड का)
panel-prompt-default-cards = डिफ़ॉल्ट (कार्ड का)
panel-prompt-each-own = हर किरदार का अपना
panel-who-you-are-in-this-chat = इस चैट में आप कौन हैं
panel-use-in-this-chat = इस चैट में इस्तेमाल करें
panel-click-a-reply = कोई जवाब क्लिक करें और देखें कि उसमें क्या इस्तेमाल हुआ।
chat-translate-offer = यह किरदार { $name } में है। कार्ड का अनुवाद करें?
