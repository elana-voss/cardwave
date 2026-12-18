### UI के शब्द हिंदी में: सर्वर के एरर जवाब, api/generated/Code.ts (errors.ts) के हर कोड के लिए एक,
### `error-<code>`, "_" की जगह "-"; शब्द-सूची hi.ftl के शुरू में है।

## अनुरोध, जैसा सर्वर ने उसे लिया

error-request-failed = यह नहीं हो सका। फिर से कोशिश करें।
error-internal = Cardwave में कुछ गड़बड़ हो गई। फिर से कोशिश करें।
error-bad-request = Cardwave यह अनुरोध पढ़ नहीं सका। पेज फिर से लोड करें और दोबारा कोशिश करें।
error-forbidden = इसकी अनुमति नहीं है।
error-no-such-path = Cardwave में ऐसा कोई पेज नहीं है। पेज फिर से लोड करें और दोबारा कोशिश करें।
error-method-not-allowed = Cardwave यहाँ यह नहीं करता। पेज फिर से लोड करें और दोबारा कोशिश करें।
error-too-large = यह बहुत बड़ा है। कोई छोटी फ़ाइल आज़माएँ।
error-unsupported-type = Cardwave यहाँ इस तरह की फ़ाइल नहीं लेता।

## पासवर्ड और अकाउंट

error-locked = पासवर्ड दिए जाने तक Cardwave लॉक है।
error-sign-in = पहले साइन इन करें।
error-password-wrong = गलत पासवर्ड।
error-password-needed = पासवर्ड चाहिए।
error-current-password-needed = मौजूदा पासवर्ड चाहिए।
error-backup-password-needed = इस बैकअप के लिए उसका पासवर्ड चाहिए।
error-too-many-tries = बहुत बार गलत पासवर्ड। { $seconds } सेकंड बाद फिर से कोशिश करें।
error-owner-only = { $action ->
    [use_its_files] इसकी फ़ाइलें इस्तेमाल करने
    [use_its_folders] इसके फ़ोल्डर इस्तेमाल करने
    [choose_its_models] इसके मॉडल चुनने
    [lock_Cardwave] Cardwave लॉक करने
   *[other] ऐसा करने
} की अनुमति सिर्फ़ इस कंप्यूटर के अकाउंट को है।
error-firewall-declined = Windows को आपकी अनुमति नहीं मिली।
error-no-password-to-lock = Cardwave सिर्फ़ तभी लॉक होता है जब पासवर्ड चालू हो।
error-remote-sign-in-off = यह अकाउंट किसी दूसरे डिवाइस से साइन इन नहीं कर सकता। इसे अकाउंट › शेयरिंग में चालू करें।
error-no-password-on = कोई पासवर्ड चालू नहीं है।
error-no-password-set = इस अकाउंट के लिए कोई पासवर्ड सेट नहीं है।
error-password-kept = इस कंप्यूटर के एक अकाउंट का पासवर्ड है: वह उसी से साइन इन करता है।
error-account-busy = Cardwave अभी इस खाते के लिए काम कर रहा है: कोई जवाब, कोई तस्वीर, कोई कोडिंग काम, कोई नया किरदार, किरदारों को पढ़ना या किसी चैट की याददाश्त; उसके पूरा होने पर फिर से कोशिश करें।
error-restore-busy = Cardwave अभी काम कर रहा है: कोई जवाब, कोई तस्वीर, कोई कोडिंग काम, कोई नया किरदार, किरदारों को पढ़ना या किसी चैट की याददाश्त; उसके पूरा होने पर फिर से कोशिश करें।
error-backup-needs-password = बैकअप के लिए पासवर्ड चाहिए।

## जिसके बारे में पूछा गया

error-not-found = { $what ->
    [account] ऐसा कोई अकाउंट
    [asset] कार्ड में ऐसी कोई फ़ाइल
    [attachment] ऐसा कोई अटैचमेंट
    [card] ऐसा कोई कार्ड
    [card_version] ऐसा कोई कार्ड वर्ज़न
    [chat] ऐसी कोई चैट
    [chat_character] चैट में ऐसा कोई किरदार
    [checkpoint] ऐसा कोई चेकपॉइंट
    [deleted_message] ऐसा कोई हटाया गया मैसेज
    [document] ऐसा कोई डॉक्यूमेंट
    [expression] ऐसा कोई एक्सप्रेशन
    [expression_pack] एक्सप्रेशन सेट
    [figure] ऐसा कोई फ़िगर
    [kind_of_model] मॉडल का ऐसा कोई प्रकार
    [language] ऐसी कोई भाषा
    [lorebook] ऐसी कोई लोरबुक
    [lorebook_entry] ऐसी कोई लोरबुक एंट्री
    [memory] ऐसी कोई याद
    [message] ऐसा कोई मैसेज
    [model] ऐसा कोई मॉडल
    [persona] ऐसा कोई पर्सोना
    [picture] ऐसी कोई तस्वीर
    [preset] ऐसा कोई प्रीसेट
    [prompt_preset] ऐसा कोई प्रॉम्प्ट प्रीसेट
    [provider] ऐसा कोई प्रोवाइडर
    [question] ऐसा कोई सवाल
    [task] ऐसा कोई टास्क
    [tool] ऐसा कोई टूल
    [user] ऐसा कोई अकाउंट
    [voice] ऐसी कोई आवाज़
   *[other] ऐसी कोई चीज़
} नहीं है। हो सकता है उसे मिटा दिया गया हो।
error-chat-busy = { $what ->
    [coding_task] इस चैट का एक कोडिंग काम चल रहा है; पहले उसे रोकें।
   *[other] इस चैट में एक जवाब लिखा जा रहा है; पहले उसे रोकें।
}
error-no-provider = { $what ->
    [chat_model] अभी कोई चैट मॉडल नहीं चुना गया है। सेटिंग्स › मॉडल में एक चुनें।
   *[other] अभी कोई प्रोवाइडर सेट अप नहीं है। सेटिंग्स › प्रोवाइडर में एक जोड़ें।
}
error-provider-refused = { $refusal ->
    [key] प्रोवाइडर ने की नहीं मानी: इसे सेटिंग्स › प्रोवाइडर में जाँचें।
    [paid] प्रोवाइडर इसके लिए भुगतान चाहता है: क्रेडिट जोड़ें, या ऐसा मॉडल चुनें जो आपके प्लान में शामिल हो।
    [busy] प्रोवाइडर के पास क्रेडिट नहीं बचा या वह व्यस्त है: बाद में फिर कोशिश करें।
    [down] प्रोवाइडर जवाब नहीं दे रहा: बाद में फिर कोशिश करें।
    [fault] प्रोवाइडर की तरफ़ गड़बड़ी हुई: { $reason } बाद में फिर कोशिश करें।
    [no_model] प्रोवाइडर अब यह मॉडल नहीं देता: सेटिंग्स › मॉडल में कोई दूसरा चुनें।
    [too_long] मॉडल को एक बार में जितना पढ़ सकता है, उससे ज़्यादा भेजा गया: सेटिंग्स › मॉडल में ऐसा मॉडल चुनें जो ज़्यादा पढ़ सके।
   *[other] प्रोवाइडर ने इसे मना किया: { $reason }
}
error-model-declined = { $model } ने इसे लिखने से मना कर दिया। संदेश बदलें, या कोई दूसरा मॉडल चुनें।
error-model-sees-no-pictures = { $model } तस्वीरें नहीं देख सकता, और हेल्पर मॉडल इस तस्वीर का वर्णन नहीं कर सका। ऐसा चैट या हेल्पर मॉडल चुनें जो तस्वीरें देख सके।
error-card-trashed = किरदार ट्रैश में है; पहले उसे रीस्टोर करें।
error-lorebook-trashed = लोरबुक “{ $name }” ट्रैश में है; इस्तेमाल करने के लिए उसे रीस्टोर करें।
error-own-lorebook-flags = किसी किरदार की अपनी लोरबुक किरदार के साथ जाती है: उसे अकेले न स्टार किया जा सकता है, न आर्काइव, न ट्रैश में भेजा जा सकता है और न हर चैट में इस्तेमाल किया जा सकता है।

## फ़ोल्डर और फ़ाइलें

error-no-such-folder = इस कंप्यूटर पर { $folder } नाम का कोई फ़ोल्डर नहीं है।
error-folder-not-chosen = पहले एक फ़ोल्डर चुनें।
error-drive-root-to-watch = ड्राइव के रूट में नज़र रखने के लिए बहुत कुछ है; उसके अंदर का कोई फ़ोल्डर चुनें।
error-drive-root-for-model = किसी ड्राइव के रूट में AI को देने के लिए बहुत कुछ है; उसके अंदर का कोई फ़ोल्डर चुनें।
error-data-folder = उस फ़ोल्डर में Cardwave का अपना डेटा है, या वह उसके अंदर है; कोई दूसरा चुनें।
error-commands-unsafe = इस कंप्यूटर पर कमांड सुरक्षित रूप से नहीं चल सकतीं: इसके सिस्टम में उनके लिए कोई सैंडबॉक्स नहीं है।
error-files-tool-off = पहले सेटिंग्स › एडवांस्ड › AI के लिए टूल में “फ़ाइलें” चालू करें: टीम उसी से टास्क के फ़ोल्डर को पढ़ती और लिखती है।

## तस्वीरें, जवाब और आवाज़ें

error-picture-words-missing = पहले बताएँ कि तस्वीर में क्या दिखे।
error-picture-words-too-long = तस्वीर में क्या दिखे, यह { $most } अक्षरों से लंबा है।
error-picture-needs-words = बताएँ कि तस्वीर में क्या दिखे।
error-goal-missing = बताएँ कि टीम को क्या करना है।
error-dictation-not-set-up = वॉइस टाइपिंग सेट अप नहीं है: सेटिंग्स › मॉडल › वॉइस टाइपिंग।
error-direction-without-go-on = संकेत सिर्फ़ जारी रखें के साथ काम करता है।
error-again-or-go-on = जवाब या तो फिर से लिखा जाता है या जारी रखा जाता है, दोनों नहीं।
error-again-not-reply = सिर्फ़ किसी किरदार का जवाब फिर से लिखा जा सकता है।
error-no-reply-to-write-again = चैट में फिर से लिखने के लिए कोई जवाब नहीं है।
error-no-text = AI ने कोई टेक्स्ट नहीं भेजा। फिर कोशिश करें।
error-worker-no-answer = हेल्पर मॉडल ने कोई जवाब नहीं दिया।
memory-not-kept = हेल्पर मॉडल इस चैट की मेमोरी नहीं रख सका। { $failure }
reply-left-failed = जवाब जैसा लिखा गया था वैसा ही रहेगा: संपादन मॉडल उसे कस नहीं सका। { $failure }
reply-left-no-reply = जवाब जैसा लिखा गया था वैसा ही रहेगा: संपादन मॉडल के उत्तर में कोई संपादित जवाब नहीं था।
reply-left-own-fault = जवाब जैसा लिखा गया था वैसा ही रहेगा: Cardwave उसे कस नहीं सका।
reply-left-nothing = जवाब जैसा लिखा गया था वैसा ही रहेगा: संपादन मॉडल को बदलने लायक कुछ नहीं मिला।
error-unknown-voice = “{ $voice }” नाम की कोई आवाज़ नहीं है।
error-nothing-to-read = पढ़ने के लिए कुछ नहीं है।
error-voice-not-downloaded = आवाज़ डाउनलोड नहीं की गई है।
error-voice-failed = पढ़कर सुनाना नहीं हो पाया। फिर से कोशिश करें।
error-stopping = Cardwave बंद हो रहा है।
error-download-failed = डाउनलोड नहीं हो पाया। कनेक्शन जाँचें और फिर से कोशिश करें।
error-search-model-failed = सर्च मॉडल नहीं चल पाया। Cardwave थोड़ी देर में फिर से कोशिश करेगा।
error-models-not-listed = प्रोवाइडर के मॉडल की सूची नहीं मिल पाई। पता और कुंजी जांचें, फिर दोबारा कोशिश करें।
error-file-not-imported = फ़ाइल पढ़ी नहीं जा सकी: Cardwave इसका फ़ॉर्मैट नहीं जानता।
error-describing-failed = हेल्पर मॉडल किरदार का विवरण नहीं लिख सका।

## किसी हिस्से की विफलताओं के प्रकार: हर एक अपने शब्द `what` (या `whose`) से चुनता है, यानी जिस चीज़ के बारे में है

error-needed = { $what ->
    [persona_name] पर्सोना का नाम होना चाहिए।
    [account_name] अकाउंट का नाम होना चाहिए।
    [card_title] किरदार को एक शीर्षक चाहिए।
    [character_name] किरदार का नाम होना चाहिए।
    [chat_character] चैट में एक किरदार होना चाहिए।
    [chat_title] चैट के शीर्षक में शब्द होने चाहिए।
    [context_size] Cardwave नहीं जानता कि { $model } एक बार में कितना पढ़ता है। सेटिंग्स › एडवांस्ड में उसका संदर्भ आकार सेट करें।
    [entry_name] एंट्री का नाम होना चाहिए।
    [expression_files] एक zip फ़ाइल (पैक किया हुआ फ़ोल्डर) या किसी सेट की तस्वीरें चुनें।
    [language] भाषा नहीं दी गई।
    [lorebook_name] लोरबुक का नाम होना चाहिए।
    [memory_text] याद में टेक्स्ट होना चाहिए।
    [message_to_improve] बेहतर करने के लिए कोई मैसेज नहीं है।
    [model_name] मॉडल का नाम देना ज़रूरी है।
    [models_folder] पहले मॉडल का एक फ़ोल्डर चुनें।
    [output_limit] Cardwave को नहीं पता कि { $model } एक बार में कितना लिखता है। थोड़ी देर में फिर से कोशिश करें।
    [password] पासवर्ड खाली नहीं हो सकता।
    [preset_name] प्रीसेट का नाम होना चाहिए।
    [rewrite_given] कुछ ज़रूरी चीज़ नहीं है। फिर कोशिश करें।
    [summary] सारांश में शब्द होने चाहिए।
    [text_to_change] बदलने के लिए कोई टेक्स्ट नहीं है।
    [text_to_read] पढ़ने के लिए कुछ नहीं है।
    [voice_name] आवाज़ का नाम होना चाहिए।
   *[other] कुछ ज़रूरी चीज़ नहीं है। फिर कोशिश करें।
}
error-too-long = { $what ->
    [account_name] अकाउंट के नाम में ज़्यादा से ज़्यादा { $name_limit } अक्षर होते हैं।
    [chat_title] चैट के शीर्षक में ज़्यादा से ज़्यादा { $title_limit } अक्षर होते हैं।
    [document] { $name } बहुत लंबा है: डॉक्यूमेंट में ज़्यादा से ज़्यादा 20,00,000 अक्षर होते हैं।
    [entry_name] एंट्री के नाम में ज़्यादा से ज़्यादा { $max_name } अक्षर होते हैं।
    [field_name] फ़ील्ड के नाम में 1 से { $max_field } चिह्न होते हैं।
    [lorebook_name] लोरबुक के नाम में ज़्यादा से ज़्यादा { $max_name } अक्षर होते हैं।
    [memory_text] याद में ज़्यादा से ज़्यादा { $text_limit } अक्षर होते हैं।
    [persona_name] पर्सोना के नाम में ज़्यादा से ज़्यादा { $max_name } अक्षर होते हैं।
    [provider_name] नाम में ज़्यादा से ज़्यादा { $name_limit } अक्षर होते हैं।
    [unsaved_text] बिना सेव किया टेक्स्ट ज़्यादा से ज़्यादा { $max_text } चिह्न रखता है।
    [voice_name] आवाज़ के नाम में ज़्यादा से ज़्यादा { $name_most } अक्षर होते हैं।
   *[other] यह { $most } अक्षरों से लंबा है।
}
error-out-of-range = { $what ->
    [authors_note_depth] नोट एक या उससे ज़्यादा मैसेज पीछे रखा जाता है।
    [companion_size] साथी का आकार स्क्रीन की ऊँचाई के { $start } से { $end } प्रतिशत तक होता है।
    [context_size] कॉन्टेक्स्ट का आकार कम से कम 512 टोकन होना चाहिए।
    [entry_chance] एंट्री की संभावना ज़्यादा से ज़्यादा 100 प्रतिशत होती है।
    [provider_setting] { $name } { $min } से { $max } तक होना चाहिए।
    [reply_length] जवाब की लंबाई 1 से { $most_reply_length } टोकन तक होनी चाहिए।
    [slider] स्लाइडर 0 से 100 तक जाता है।
    [talk_pause] रुकना 0 से { $most_talk_pause } सेकंड तक होना चाहिए।
    [talk_replies] लगातार जवाब 1 से { $most_talk_replies } तक होने चाहिए।
    [talkativeness] बातूनीपन 0 से 100 तक होता है।
    [voice_speed] गति { $start }% से { $end }% तक होती है।
   *[other] यह { $least } से { $most } तक होना चाहिए।
}
error-taken = { $what ->
    [card_in_library] पहले से आपकी लाइब्रेरी में है।
    [account_name] एक दूसरे अकाउंट का नाम “{ $name }” है।
    [card_language] कार्ड पहले से { $name } में है।
    [chat_character] { $name } पहले से इस चैट में है।
    [chat_character_twice] { $name } इस चैट में दो बार है।
    [lorebook_same_name] कार्ड में अब इसी नाम की एक लोरबुक या एंट्री है।
    [model_file] { $name } पहले से फ़ोल्डर में है।
    [preset_name] एक दूसरे प्रीसेट का नाम “{ $name }” है।
    [tool_name] { $name } नाम का टूल पहले से है; कोई दूसरा नाम चुनें।
   *[other] यह पहले से मौजूद है।
}
error-in-trash = { $what ->
    [card] किरदार ट्रैश में है; पहले उसे रीस्टोर करें।
    [card_to_chat] किरदार ट्रैश में है; फिर से चैट करने के लिए किरदार को रीस्टोर करें।
    [chat] चैट ट्रैश में है; पहले उसे रीस्टोर करें।
    [chat_card] इसका किरदार “{ $title }” ट्रैश में है; पहले किरदार को रीस्टोर करें।
    [lorebook] लोरबुक “{ $name }” ट्रैश में है; पहले उसे रीस्टोर करें।
    [lorebook_to_use] लोरबुक “{ $name }” ट्रैश में है; इस्तेमाल करने के लिए उसे रीस्टोर करें।
    [persona_default] ट्रैश वाला पर्सोना डिफ़ॉल्ट नहीं हो सकता; पहले उसे रीस्टोर करें।
    [persona_to_use] पर्सोना “{ $name }” ट्रैश में है; इस्तेमाल करने के लिए उसे रीस्टोर करें।
   *[other] यह ट्रैश में है; पहले उसे रीस्टोर करें।
}
-card-unreadable = यह फ़ाइल ऐसा कैरेक्टर कार्ड नहीं है जिसे Cardwave पढ़ सके। इसे उसी ऐप से फिर से एक्सपोर्ट करें जिससे यह आई है।
error-not-readable = { $what ->
    [damaged_key] इसकी कुंजी खराब है।
    [json] फ़ाइल सही JSON नहीं है।
    [lorebook] फ़ाइल में कोई लोरबुक नहीं है।
    [lorebook_not_card] फ़ाइल एक किरदार कार्ड है, लोरबुक नहीं।
    [account_picture] तस्वीर ऐसी PNG या JPEG नहीं है जो पढ़ी जा सके और जिसकी हर भुजा ज़्यादा से ज़्यादा 4,096 पिक्सेल हो।
    [attachment_picture] तस्वीर PNG, JPEG या WebP फ़ाइल होती है।
    [backup] यह फ़ाइल Cardwave का बैकअप नहीं है।
    [backup_damaged] यह बैकअप खराब है।
    [backup_newer] यह बैकअप Cardwave के नए वर्ज़न से बना है। इसे वापस लाने के लिए Cardwave अपडेट करें।
    [backup_older] यह बैकअप Cardwave { $floor } से पुराने वर्ज़न से बना है, जिसे यह वर्ज़न नहीं पढ़ सकता। पहले इसे Cardwave { $floor } में वापस लाएँ, फिर वहाँ नया बैकअप बनाएँ।
    [backup_key] यह बैकअप खराब है: इसकी कुंजी पढ़ी नहीं जा सकती।
    [base64] यह base64 नहीं है।
    [base64_file] { $name } base64 नहीं है।
    [card_defined_twice] { -card-unreadable }
    [card_file_name] कार्ड में एक फ़ाइल का नाम इस्तेमाल नहीं हो सकता।
    [card_reference] इससे कार्ड के किसी हिस्से का नाम नहीं मिलता।
    [ccv4_version] यह कार्ड Cardwave के नए वर्ज़न से बना है। इसे खोलने के लिए Cardwave अपडेट करें।
    [comfyui_address] ComfyUI का पता पढ़ा नहीं जा सकता।
    [comfyui_answer] ComfyUI का जवाब पढ़ा नहीं जा सकता।
    [dictation_recording] रिकॉर्डिंग पढ़ी नहीं जा सकी। फिर से रिकॉर्ड करें।
    [document_text] { $name } में पढ़ने लायक कोई टेक्स्ट नहीं है।
    [document_type] डॉक्यूमेंट .txt, .md, .pdf या .docx फ़ाइल होता है।
    [downloaded_model] डाउनलोड की गई फ़ाइल वह मॉडल नहीं है।
    [expression_pack] इसकी कोई भी तस्वीर अंग्रेज़ी में किसी मूड के नाम पर नहीं है, जैसे joy.png या anger.png (PNG, JPEG, WebP या GIF)।
    [figure_file] { $file_name } उस तरह की फ़ाइल नहीं है।
    [figure_still] फ़िगर की स्थिर तस्वीर ज़्यादा से ज़्यादा 4 MB की PNG नहीं है।
    [figure_type] 3D फ़िगर VRM, GLB या FBX फ़ाइल होता है।
    [folder_read] फ़ोल्डर पढ़ा नहीं जा सकता।
    [format_version] { -card-unreadable }
    [image_model_answer] इमेज मॉडल का जवाब पढ़ा नहीं जा सकता।
    [image_model_picture] इमेज मॉडल की तस्वीर पढ़ी नहीं जा सकती।
    [key_characters] की में ऐसे अक्षर हैं जो की में नहीं हो सकते। इसे प्रोवाइडर की साइट से फिर से कॉपी करें।
    [lorebook_empty] लोरबुक खाली है।
    [lorebook_entries] लोरबुक में कोई एंट्री नहीं है।
    [lorebook_file] लोरबुक पढ़ी नहीं जा सकती।
    [lorebook_named] लोरबुक “{ $name }” पढ़ी नहीं जा सकती।
    [lorebook_named_empty] लोरबुक “{ $name }” खाली है।
    [models_dev_list] मॉडल की सूची पढ़ी नहीं जा सकती।
    [models_list_answer] पता जवाब देता है, पर मॉडल की सूची के साथ नहीं।
    [models_list_missing] मॉडल की सूची नहीं आई।
    [name_characters] नाम में ऐसे अक्षर हैं जो नाम में नहीं हो सकते।
    [no_lorebook] यह कोई लोरबुक नहीं है।
    [pdf] PDF पढ़ी नहीं जा सकती।
    [picture] तस्वीर PNG, JPEG या WebP नहीं है।
    [picture_server_answer] पिक्चर सर्वर का जवाब पढ़ा नहीं जा सकता।
    [picture_unreadable] तस्वीर पढ़ी नहीं जा सकती।
    [png] यह PNG फ़ाइल नहीं है।
    [no_card] इस फ़ाइल में कोई कैरेक्टर कार्ड नहीं है।
    [png_damaged] PNG खराब है।
    [charx] Cardwave अभी CHARX कार्ड फ़ाइलें इम्पोर्ट नहीं कर सकता। कार्ड को PNG या JSON के रूप में एक्सपोर्ट करें।
    [provider_address] पता एक सीधा वेब पता होना चाहिए, जैसे https://api.openai.com/v1।
    [provider_website] प्रोवाइडर की वेबसाइट example.com जैसे नाम के रूप में दें।
    [recording_format] रिकॉर्डिंग का फ़ॉर्मेट पढ़ा नहीं जा सकता।
    [recording_pcm] रिकॉर्डिंग पढ़ी नहीं जा सकी। फिर से रिकॉर्ड करें।
    [recording_rate] रिकॉर्डिंग की रेट पढ़ी नहीं जा सकती।
    [recording_short] रिकॉर्डिंग बहुत छोटी है: कम से कम { $shortest } सेकंड चाहिए।
    [recording_silent] रिकॉर्डिंग में कोई आवाज़ नहीं है।
    [recording_wav] रिकॉर्डिंग WAV फ़ाइल नहीं है।
    [sillytavern_base64] { -card-unreadable }
    [sillytavern_empty] कार्ड खाली है।
    [sillytavern_file] इस फ़ाइल का SillyTavern कार्ड पढ़ा नहीं जा सकता।
    [sillytavern_json] { -card-unreadable }
    [sillytavern_object] { -card-unreadable }
    [sillytavern_png] इस PNG का SillyTavern कार्ड पढ़ा नहीं जा सकता।
    [spec_version] { -card-unreadable }
    [spec_version_form] { -card-unreadable }
    [toml] { -card-unreadable }
    [word_file] Word फ़ाइल पढ़ी नहीं जा सकती।
    [word_text] Word फ़ाइल में कोई टेक्स्ट नहीं है।
    [workflow] वर्कफ़्लो “{ $name }” पढ़ा नहीं जा सकता।
    [workflow_api_form] वर्कफ़्लो API वाले रूप में सेव है: उसे ComfyUI में वर्कफ़्लो के रूप में सेव करें।
    [workflow_broken] वर्कफ़्लो पढ़ा नहीं जा सकता।
    [workflow_fields] वर्कफ़्लो के नोड “{ $kind }” में ऐसे फ़ील्ड हैं जिन्हें Cardwave पढ़ नहीं सकता।
    [workflow_no_node] वर्कफ़्लो में ऐसा कोई नोड नहीं है जिसे यह ComfyUI चला सके।
    [workflow_node] वर्कफ़्लो का नोड “{ $class }” इस ComfyUI में नहीं है।
    [zip] { $name } zip के रूप में पढ़ा नहीं जा सकता।
    [file] फ़ाइल पढ़ी नहीं जा सकती: { $reason }
    [folder] फ़ोल्डर पढ़ा नहीं जा सकता: { $reason }
    [folder_in_task] टास्क का फ़ोल्डर पढ़ा नहीं जा सकता: { $reason }
    [tool_arguments] मॉडल की कॉल पढ़ी नहीं जा सकी, इसलिए टूल नहीं चला: { $reason }
    [web_address] यह कोई वेब पता नहीं है।
    [page_kind] यह पेज टेक्स्ट नहीं है ({ $kind })।
   *[other] यह पढ़ा नहीं जा सकता।
}
error-too-big = { $what ->
    [card_for_worker] किरदार हेल्पर मॉडल के लिए बहुत लंबा है; ऐसा हेल्पर मॉडल चुनें जो ज़्यादा पढ़ता हो।
    [card_for_chat] किरदार चैट मॉडल के लिए बहुत लंबा है, इसलिए वह खुद जैसा नहीं रहेगा; ऐसा चैट मॉडल चुनें जो ज़्यादा पढ़ता हो, या किरदार को छोटा करें।
    [message_for_chat] संदेश चैट मॉडल के लिए बहुत लंबा है; उसे छोटा करें, उसके साथ कम तस्वीरें भेजें, या ऐसा चैट मॉडल चुनें जो ज़्यादा पढ़ता हो।
    [card_file] फ़ाइल { $most } MB से बड़ी है।
    [checkpoint_folder] फ़ोल्डर इतना बड़ा है कि हर कदम से पहले उसकी कॉपी नहीं रखी जा सकती।
    [expression_pack_size] { $name } की तस्वीरें बहुत बड़ी हैं।
    [expression_zip_files] { $name } में { $max_entries } से ज़्यादा फ़ाइलें हैं।
    [figure] 3D फ़िगर बहुत बड़ा है।
    [model_for_computer] { $name } इस कंप्यूटर के लिए बहुत बड़ा है।
    [models_dev_list] मॉडल की सूची बहुत लंबी है।
    [picture_pixels] तस्वीर बहुत बड़ी है ({ $wide } × { $high } पिक्सेल)।
    [reply] जवाब बीच में कट गया: वह बहुत लंबा हो गया।
    [file_written] { $megabytes } MB से बड़ी फ़ाइल लिखी नहीं जाती।
   *[other] यह बहुत बड़ा है।
}
error-not-now = { $what ->
    [character_has_written] इस चैट में { $name } के मैसेज हैं, इसलिए उसे इससे हटाया नहीं जा सकता।
    [coding_folder_busy] उस फ़ोल्डर में एक दूसरा कोडिंग टास्क चल रहा है; उसका इंतज़ार करें, या उसे रोकें।
    [database_busy] Cardwave व्यस्त था; फिर कोशिश करें।
    [disk_full] डिस्क भर गई है: कुछ जगह खाली करें, फिर इसे दोबारा सेट अप करें।
    [download_cancelling] इसका डाउनलोड रद्द हो रहा है; थोड़ी देर में फिर से कोशिश करें।
    [held_by_card] कोई किरदार इसका इस्तेमाल करता है; पहले इसे किरदार से हटाएँ।
    [lorebook_used_elsewhere] लोरबुक अब कहीं और इस्तेमाल हो रही है, इसलिए लाइब्रेरी में रहती है।
    [model_downloading] मॉडल डाउनलोड हो रहा है।
    [model_replying] मॉडल अभी जवाब दे रहा है; जवाब पूरा होने पर इसे हटाएँ।
    [search_model_not_downloaded] सर्च मॉडल डाउनलोड नहीं किया गया है।
    [task_running] टास्क अभी चल रहा है; पहले उसे रोकें।
   *[other] यह अभी नहीं हो सकता। थोड़ी देर में फिर कोशिश करें।
}
error-changed = { $what ->
    [lorebook_entry] लोरबुक में अब कोई दूसरी एंट्री है।
    [card_version] इस बीच कार्ड बदल गया; उसे फिर से पढ़ा जा रहा है।
    [tool_name] अब एक दूसरे टूल का नाम { $name } है।
    [two_ways] { $reference } एक साथ दो बार बदला गया; फिर कोशिश करें।
    [workflow] वर्कफ़्लो “{ $name }” ComfyUI में बदल गया: उसे सेटिंग्स › प्रोवाइडर में फिर से चुनें।
   *[other] इस बीच यह बदल गया; फिर से कोशिश करें।
}
error-not-possible = { $what ->
    [back_to_computer] सिर्फ़ सर्च और आवाज़ वापस इस कंप्यूटर पर जा सकते हैं।
    [card_about_itself] कार्ड अपने बारे में जो कहता है, वह बदला नहीं जा सकता।
    [card_change] इस कार्ड में यह बदला नहीं जा सकता।
    [card_character] कार्ड में ऐसा कोई किरदार नहीं है।
    [card_character_change] कार्ड का किरदार बदला नहीं जा सकता।
    [card_language_beside] कार्ड अपनी पहली भाषा के साथ { $name } नहीं रख सकता।
    [card_lorebook] कार्ड के साथ ऐसी कोई लोरबुक नहीं आती।
    [card_lorebook_attached] कार्ड से ऐसी कोई लोरबुक जुड़ी नहीं है।
    [card_mode] कार्ड में ऐसा कोई मोड नहीं है।
    [card_no_character] कार्ड में कोई किरदार नहीं है।
    [card_not_changed] कार्ड नहीं बदला गया।
    [card_part] यह कार्ड का ऐसा हिस्सा नहीं है जिसे बदला जा सके।
    [card_takes_no] यह कार्ड उस तरह की कोई नई चीज़ नहीं लेता।
    [card_takes_no_lorebook] कार्ड कोई लोरबुक नहीं लेता।
    [character_change] इस कार्ड में वह किरदार बदला नहीं जा सकता।
    [chat_character] चैट में ऐसा कोई किरदार नहीं है।
    [chat_lore] चैट में ऐसी कोई लोरबुक या लोरबुक एंट्री नहीं है।
    [chat_lorebook] चैट में ऐसी कोई लोरबुक नहीं है।
    [chat_mode] चैट में ऐसा कोई मोड नहीं है।
    [chat_no_character] चैट में कोई किरदार नहीं है।
    [chat_without_character] बिना किरदार वाली चैट में कोई किरदार नहीं होता।
    [chat_without_character_add] बिना किरदार वाली चैट कोई किरदार नहीं लेती।
    [checkpoint_put_back] { $path } को वापस नहीं रखा जा सकता।
    [comfyui_no_picture] ComfyUI ने कोई तस्वीर नहीं बनाई।
    [companion_not_answering] साथी ने जवाब नहीं दिया।
    [companion_not_shown] साथी दिख नहीं रहा है।
    [comfyui_queue] ComfyUI ने तस्वीर को कतार में नहीं लगाया।
    [comfyui_said] ComfyUI ने कहा: { $said }
    [continue_no_text] जवाब में जारी रखने के लिए कोई टेक्स्ट नहीं है।
    [continue_only_reply] सिर्फ़ किसी किरदार का जवाब जारी रखा जा सकता है।
    [depth_note] किसी गहराई पर नोट नहीं जोड़ा जा सकता।
    [dictation_failed] वॉइस टाइपिंग मॉडल नहीं चल पाया।
    [dictation_model_load] वॉइस टाइपिंग मॉडल लोड नहीं हो सकता।
    [dictation_model_start] वॉइस टाइपिंग मॉडल शुरू नहीं हो सकता।
    [draft_made_by] ड्राफ़्ट “{ $made }” से नहीं बनता।
    [edit_breaks_card] इस बदलाव के बाद कार्ड पढ़ा नहीं जा सकेगा।
    [entry_change] इस लोरबुक में एंट्री को इस तरह नहीं बदला जा सकता।
    [entry_taken_out] यह कोई निकाली गई लोरबुक एंट्री नहीं है।
    [export_no_character] कार्ड में एक्सपोर्ट करने के लिए कोई किरदार नहीं है।
    [greeting] यह इस किरदार की ग्रीटिंग्स में से नहीं है।
    [improve_direction] बेहतर करें खाने के शब्दों से काम करता है; यह कोई संकेत नहीं लेता।
    [key_refused] कुंजी अस्वीकार कर दी गई।
    [llama_server_start] सर्च मॉडल शुरू नहीं हो सकता। Cardwave फिर से शुरू करें और फिर कोशिश करें।
    [local_address] इस कंप्यूटर के मॉडल उनके फ़ोल्डर से मिलते हैं, सेटिंग्स › प्रोवाइडर में।
    [lorebook_change] यह लोरबुक बदली नहीं जा सकती।
    [lorebook_change_breaks] इस बदलाव के बाद लोरबुक पढ़ी नहीं जा सकेगी।
    [lorebook_new_entry] यह लोरबुक कोई नई एंट्री नहीं लेती।
    [lorebook_put_in] लोरबुक इस कार्ड में नहीं डाली जा सकती।
    [lorebook_take_out] लोरबुक इस कार्ड से नहीं निकाली जा सकती।
    [message_not_in_chat] मैसेज इस चैट का हिस्सा नहीं है।
    [message_not_in_view] मैसेज दिख नहीं रहा है।
    [model_remove] { $path } हटाया नहीं जा सकता।
    [no_folder] इस कंप्यूटर पर ऐसा कोई फ़ोल्डर नहीं है।
    [no_image_model] अभी कोई इमेज मॉडल सेट अप नहीं है: सेटिंग्स › मॉडल › इमेज में एक सेट अप करें।
    [no_local_model] उस फ़ोल्डर में “{ $id }” नाम का कोई मॉडल नहीं है।
    [no_local_models] लोकल मॉडल सेट अप नहीं हैं।
    [no_summary] कार्ड में अभी कोई सारांश नहीं है।
    [no_voice] ऐसी कोई आवाज़ नहीं है।
    [no_vulkan] इस कंप्यूटर का ग्राफ़िक्स कार्ड मॉडल नहीं चला सकता। इसके बजाय कोई प्रोवाइडर इस्तेमाल करें।
    [no_vulkan_dictation] इस कंप्यूटर का ग्राफ़िक्स कार्ड डिक्टेशन नहीं चला सकता।
    [prompt_change] इस कार्ड में उस किरदार का प्रॉम्प्ट बदला नहीं जा सकता।
    [recycle_bin_move] { $path } रीसायकल बिन में नहीं भेजा गया।
    [trash_move] { $path } कंप्यूटर के ट्रैश में नहीं भेजा गया।
    [speaker_not_in_chat] बोलने वाला इस चैट का हिस्सा नहीं है।
    [speaker_only_character] सिर्फ़ किसी किरदार के मैसेज का बोलने वाला होता है।
    [unknown_language] यह ऐसी कोई भाषा नहीं है जिसे यह ऐप जानता हो।
    [version_lacks_character] एक चैट ऐसे किरदार के साथ है जो सबसे नए वर्ज़न में नहीं है।
    [voice_runtime] ज़ोर से पढ़ने के लिए Microsoft का एक हिस्सा नहीं है: microsoft.com से Visual C++ Redistributable इंस्टॉल करें, फिर Cardwave दोबारा शुरू करें।
    [voice_runtime_other] ज़ोर से पढ़ना शुरू नहीं हो सकता: उसके लिए ज़रूरी एक हिस्सा लोड नहीं हो सका। Cardwave दोबारा इंस्टॉल करें, फिर उसे फिर से शुरू करें।
    [workflow_no_text] वर्कफ़्लो “{ $name }” में तस्वीर के शब्दों के लिए कोई टेक्स्ट फ़ील्ड नहीं है।
    [workflow_use] वर्कफ़्लो “{ $name }” इस्तेमाल नहीं हो सकता।
    [written_tools_full] आप ज़्यादा से ज़्यादा { $most_tools } टूल रख सकते हैं; पहले सेटिंग्स › एडवांस्ड › AI के लिखे टूल में एक मिटाएँ।
    [delete_not_in_trash] सिर्फ़ ट्रैश वाली चीज़ें हमेशा के लिए हटाई जा सकती हैं; पहले उसे वहाँ ले जाएँ।
    [path_outside] सिर्फ़ टास्क के फ़ोल्डर के अंदर के पाथ इस्तेमाल हो सकते हैं।
    [write_folder] यह फ़ोल्डर है, फ़ाइल नहीं।
    [page_refreshes] यह पेज बार-बार किसी दूसरे पेज पर चला जाता है।
    [page_scheme] सिर्फ़ http और https पते पढ़े जाते हैं।
    [page_closed] इस कंप्यूटर या किसी निजी नेटवर्क के पते पढ़े नहीं जाते।
    [tool_failed] { $reason }
   *[other] यह नहीं हो सकता।
}
-helper-unusable = हेल्पर मॉडल का जवाब इस्तेमाल नहीं हो सका। फिर कोशिश करें, या कोई दूसरा हेल्पर मॉडल चुनें।
error-model-answer = { $what ->
    [no_greeting] AI ने कोई ग्रीटिंग नहीं लिखी।
    [background_answer] { -helper-unusable }
    [background_text] { -helper-unusable }
    [card_texts] AI का जवाब किरदार के टेक्स्ट नहीं था।
    [classification] { -helper-unusable }
    [example_messages] AI ने कोई उदाहरण मैसेज नहीं लिखा।
    [no_example_message] AI ने बिना टेक्स्ट का एक उदाहरण मैसेज लिखा।
    [json] AI का जवाब माँगे गए रूप में नहीं था।
    [keywords] { -helper-unusable }
    [logline] { -helper-unusable }
    [no_chat_reply] AI के प्रोवाइडर ने कोई चैट जवाब नहीं भेजा।
    [no_fitting_answer] AI ने तीन कोशिशों में कोई काम का जवाब नहीं दिया।
    [no_picture] इमेज मॉडल ने बिना तस्वीर के जवाब दिया।
    [no_plan] प्लानर ने कोई योजना नहीं बनाई।
    [no_text] AI ने कोई टेक्स्ट नहीं भेजा।
    [picture_address] इमेज मॉडल की तस्वीर ऐसे पते पर है जहाँ से उसे लाया नहीं जाता।
    [picture_art] तस्वीर नहीं बन सकी; फिर कोशिश करें।
    [picture_field] हेल्पर मॉडल को तस्वीर के शब्दों के लिए कोई फ़ील्ड नहीं मिला।
    [picture_server_no_picture] पिक्चर सर्वर ने बिना तस्वीर के जवाब दिया।
    [picture_words] हेल्पर मॉडल ने तस्वीर के लिए कोई शब्द नहीं लिखे।
    [rating] { -helper-unusable }
    [reply_broke_off] जवाब बीच में टूट गया।
    [reply_cut_off] जवाब मॉडल की लंबाई की सीमा तक पहुँच गया।
    [needs] { -helper-unusable }
    [rounds] टीम ने { $rounds } राउंड में अपना काम पूरा नहीं किया।
    [search_left_out] सर्च मॉडल ने एक टेक्स्ट छोड़ दिया।
    [search_model] सर्च मॉडल का जवाब पढ़ा नहीं जा सकता।
    [search_tokens] सर्च मॉडल के टोकन पढ़े नहीं जा सकते।
    [title] { -helper-unusable }
    [too_many_tools] AI ने बहुत ज़्यादा टूल चलाए।
    [worker_mode] { -helper-unusable }
    [worker_texts] { -helper-unusable }
    [server_reported] AI के प्रोवाइडर ने बताया: { $reason }
   *[other] AI का जवाब इस्तेमाल नहीं हो सकता।
}
error-timed-out = { $whose ->
    [comfyui] ComfyUI ने समय पर तस्वीर नहीं बनाई।
    [llama_server] सर्च मॉडल समय पर तैयार नहीं हुआ। फिर कोशिश करें।
    [model] AI ने समय पर जवाब नहीं दिया। फिर कोशिश करें।
    [model_server] AI के प्रोवाइडर ने समय पर जवाब नहीं दिया। फिर कोशिश करें।
    [search_model] सर्च मॉडल ने समय पर जवाब नहीं दिया।
   *[other] समय पर जवाब नहीं आया।
}
error-unreachable = { $whose ->
    [comfyui] ComfyUI तक नहीं पहुँचा जा सकता।
    [image_model] इमेज मॉडल तक नहीं पहुँचा जा सकता।
    [model_download] मॉडल की फ़ाइल डाउनलोड नहीं हो सकती।
    [model_server] AI का प्रोवाइडर जवाब नहीं दे रहा: बाद में फिर कोशिश करें, या कनेक्शन जाँचें।
    [picture_address] तस्वीर लाई नहीं जा सकती।
    [picture_server] पिक्चर सर्वर तक नहीं पहुँचा जा सकता।
    [provider_voices] प्रोवाइडर की आवाज़ों तक नहीं पहुँचा जा सकता।
    [search_model] सर्च मॉडल जवाब नहीं देता।
    [provider_voice] प्रोवाइडर की आवाज़ तक नहीं पहुँचा जा सकता।
    [provider_search_model] प्रोवाइडर के सर्च मॉडल तक नहीं पहुँचा जा सकता।
    [search] वेब सर्च तक नहीं पहुँचा जा सकता: { $reason }
    [page] पेज तक नहीं पहुँचा जा सकता: { $reason }
   *[other] वहाँ तक नहीं पहुँचा जा सकता।
}
error-answered = { $whose ->
    [comfyui] ComfyUI का जवाब: { $status }।
    [model_download] मॉडल के सर्वर ने { $status } से जवाब दिया। कनेक्शन ठीक है; बाद में फिर कोशिश करें।
    [model_server] AI के प्रोवाइडर ने { $status } से जवाब दिया। बाद में फिर कोशिश करें।
    [picture_server] पिक्चर सर्वर का जवाब: { $status }।
    [provider_voices] प्रोवाइडर की आवाज़ों का जवाब: { $status }।
    [search_model] सर्च मॉडल का जवाब: { $status }।
    [search] वेब सर्च का जवाब: { $status }।
    [page] पेज का जवाब: { $status }।
   *[other] जवाब: { $status }।
}
error-answered-said = { $said ->
    [did_not_take_the_key] प्रोवाइडर ने की नहीं मानी।
    [asks_for_a_key] प्रोवाइडर एक की माँगता है।
   *[other] इस पते पर प्रोवाइडर की मॉडलों की कोई सूची नहीं है।
}
