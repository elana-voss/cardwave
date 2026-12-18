## card-block (card/card-block.ts)

card-block-text = { $madeBy }・{ $under }

## coding (chat/coding.ts)

coding-the-team = AIチーム
coding-open-task = コーディングタスクを開く
coding-undo-all = すべて元に戻す
coding-put-the-folder-back = フォルダーをタスクの前の状態に戻しますか？
coding-add-an-export-of = チャットをMarkdownでエクスポートする機能を、テストつきで追加して。
coding-c-users-you-projects =
    { $system ->
        [linux] /home/you/Projects/app
       *[other] C:\Users\you\Projects\app
    }
coding-start-a-coding-task = コーディングタスクを始める
coding-start = 開始
coding-goal = 目標
coding-a-checkpoint-is-kept = Cardwaveは各ステップの前にフォルダーのコピーを残すので、どのステップも元に戻せます。

## composer (chat/composer.ts)

composer-whoever-is-named-replies = 名前を呼ばれたキャラクターが返信
composer-the-character-named-in = 最新のメッセージで名前を呼ばれたキャラクターが返信します。呼ばれていなければ、ほかのキャラクターのうち誰かがランダムに返信します。
composer-each-replies-in-turn = 順番に返信
composer-the-characters-reply-one = サイドパネルの並び順に、キャラクターが一人ずつ返信します。
composer-a-random-one-replies = ランダムに一人が返信
composer-one-of-the-characters = キャラクターのうち一人がランダムに返信します。直前に話したキャラクターは除きます。
composer-keep-replying-by-themselves = キャラクター同士で話し続ける
composer-write-for-me = 私の代わりに書いて
composer-uses-what-you-typed = AIがメッセージを書きます。入力した内容は手がかりになり、送信はされません。
composer-improve = メッセージを改善
composer-rewrites-what-you-typed = 入力した内容を書き直します
composer-attach-picture-or-document = 画像またはドキュメントを添付
composer-ai-draws-a-picture = AIがチャットに絵を描きます。入力した内容が手がかりになります
composer-joins-this-chat = 別のキャラクターがこのチャットに加わります
composer-add-or-write = 添付するか、AIに書かせる
composer-message = メッセージ
composer-send = 送信
composer-writing-your-message = メッセージを作成中…
composer-who-replies = 返信するキャラクター：{ $says }
composer-writes-every-reply = { $name }がすべての返信を書きます。
composer-who-replies-group = 誰が返信するか
composer-joined-the-chat = { $name }がチャットに参加しました。
composer-message-improved = メッセージを改善しました。
composer-message-written-for-you = メッセージを代わりに書きました。
composer-message-2 = { $whom }へのメッセージ
composer-replies = { $name }が返信
composer-remove-the-quote = 引用を外す
composer-write-a-message-to-go = 引用に添えるメッセージを書いてください

## dictate (chat/dictate.ts)

dictate-dictate = 音声入力
mic-none = マイクが見つかりません。マイクを接続してから、もう一度お試しください。
mic-not-allowed-desktop = Cardwaveはマイクを使えません。コンピューターのプライバシー設定の「マイク」で許可してください。
mic-not-allowed-browser = このページはマイクを使えません。ブラウザーのこのサイトの設定で許可してください。
mic-not-started = マイクを起動できませんでした。マイクを使っているほかのプログラムを閉じてから、もう一度お試しください。
mic-not-offered = このアドレスではブラウザーがマイクを使わせません。Cardwave が動いているコンピューターでマイクを使ってください。
dictate-dictation-failed = 音声入力に失敗しました: { $reason }。もう一度お試しください。
dictate-writing-what-was-said = 話した内容を書き起こし中…
dictate-nothing-was-heard = 何も聞こえませんでした。
dictate-stop-dictating = 音声入力を停止

## header (chat/header.ts)

header-chat-title = チャットのタイトル
header-the-title-was-not = タイトルを保存できませんでした: { $reason }。もう一度お試しください。
header-automatic = 自動
header-automatic-sub = 書いた内容から、下のモードのどれかを選びます
header-new-chat-with-these = このキャラクターたちと新しいチャット
header-new-chat-with = { $name }と新しいチャット
header-add-to-favourites = お気に入りに追加
header-remove-from-favourites = お気に入りから外す
header-chat-options = チャットのオプション
header-with = { $join }と一緒に

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = あなた
messages-writing = 作成中…
messages-message-and-the-after = メッセージとその後の{ $after }を削除しました。
messages-message-deleted = メッセージを削除しました。
messages-branch-from-here = ここから別の展開を試す
messages-edit-message = メッセージを編集
messages-quote = 引用
messages-stop-reading = 読み上げを停止
messages-read-aloud = 読み上げ
messages-message-options = メッセージのオプション
messages-previous-version = 前のバージョン
messages-next-version = 次のバージョン
messages-write-again = 書き直す
messages-continue-reply = この返信の続きを書く
messages-version-of = { $count } 件中のバージョン { $at }
messages-delete-versions = 削除（すべてのバージョン、{ $count } 件）
messages-delete-version = このバージョンを削除
messages-continue-uses-what-you = この返信を続ける · 欄の言葉が方向を決めます
messages-generate-reply = 返信を生成

## narration (narration.ts)

narration-show-pictures-from-the = ウェブの画像を表示
narration-a-picture-from-another = 他のウェブサイトの画像を非表示にしています。読み込むと、チャットを開いたことがそのウェブサイトに伝わります。
narration-you-can-change-this = これは設定 › 外観でいつでも変更できます。

## panel (chat/panel.ts)

panel-in-trash = （ゴミ箱内）
panel-remove-from-this-chat = このチャットから外す
panel-chat-details = チャットの詳細
panel-in-trash-locked = ゴミ箱内：変更するにはチャットを元に戻してください。
nodes-part = ストーリー監督
nodes-dial = 強さ
nodes-dial-off = オフ
nodes-dial-gentle = 穏やか
nodes-dial-balanced = バランス
nodes-dial-bold = 大胆
nodes-dial-total-chaos = 完全なカオス
nodes-rhythm = 実行する頻度
nodes-rhythm-every1 = 毎回の返信
nodes-rhythm-every2 = 2回の返信ごと
nodes-rhythm-every3 = 3回の返信ごと
nodes-rhythm-every5 = 5回の返信ごと
nodes-show = 動作を表示
nodes-none = ストーリー監督の状態はまだありません。次の返信で用意されます。
nodes-turn = ターン { $turn }
nodes-goal = 目標: { $goal }
nodes-phase = 段階: { $phase }
nodes-scene = 場面: { $place }、{ $time }。居合わせる人: { $present }
nodes-characters = キャラクター
nodes-pool = プール
nodes-node = { $kind } · 確率 { $chance } · 待機 { $wait } · 持続 { $lifetime } · 休止 { $quiet } まで
nodes-holds = 現在成立
nodes-holds-not = 不成立
nodes-record = そのターン
nodes-roll = 確率での判定 { $likelihood }（基本率 { $rate }、圧力 { $pressure }）: { $won ->
    [yes] 成功
    [no] 失敗
   *[other] { $won }
}
nodes-roll-second = 確率での2回目の判定 { $likelihood }: { $won ->
    [yes] 成功
    [no] 失敗
   *[other] { $won }
}
nodes-ready = 準備済み: { $nodes }
nodes-ready-none = 準備済み: なし
nodes-drawn = 選ばれた: { $node }
nodes-drawn-none = 選ばれた: なし
nodes-fired = 発動: { $nodes }
nodes-effects = { $node } の変更: { $changes }
nodes-effects-none = { $node } は何も変えなかった
nodes-effect-know = { $topic } を知る: { $value } (確度 { $sure })
nodes-effect-flag = フラグ { $name }: { $value }
nodes-effect-event = 出来事の記録: { $line }
nodes-effect-goal = 目標: { $goal }
nodes-effect-phase = 段階: { $phase }
nodes-effect-scene = 場面が変わる
nodes-phase-ended = フェーズが終わった
nodes-scene-ended = 場面が変わった
nodes-follow-ups = 追加された続き: { $nodes }
nodes-pushed-out = 押し出された: { $nodes }
nodes-not-applied = 適用されなかった: { $changes }
nodes-dropped-no-character = { $character } はチャットにいない
nodes-dropped-locked = { $emotion } はロック中
nodes-dropped-flags-full = フラグ { $name }: 新しいフラグの空きがない
nodes-block = 送信されたブロック
nodes-block-none = 送信されなかった
nodes-answer = 監督の応答
nodes-not-due = このターンは実行の番ではない
nodes-setup-run = 準備の実行
nodes-outcome = { $outcome ->
    [ran] 実行された
    [failed] 失敗: 呼び出しが失敗した
    [timed_out] 失敗: 時間切れ
    [unreadable] 失敗: 応答を読めなかった
    [cut] 失敗: 応答が途中で切れた
    [played_again] 再生し直し: 保存された応答
   *[other] { $outcome }
}
nodes-unread = 読めなかった理由: { $why ->
    [no_object] JSONオブジェクトを含まない
    [not_json] オブジェクトが正しいJSONではない
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] 修正
    [refused] 拒否
    [dropped] 破棄
    [cut] 切り詰め
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] この部分を持つ回答はない
    [not_a_list] リストではない
    [not_a_text] テキストではない
    [not_true_or_false] 真でも偽でもない
    [not_an_object] オブジェクトではない
    [unreadable] 形式を読めなかった
    [not_a_phase] 段階ではない
    [not_a_time_of_day] 時間帯ではない
    [not_in_pool] プールにこの名前のノードはない
    [no_text] テキストがない
    [condition_not_a_text] 条件がテキストではない
    [not_a_value] ノードが変えられる値ではない
    [not_a_flag] チャットやキャラクターのフラグではない
    [unknown_name] どの条件も読めないものを指している
    [no_character] チャットにいないキャラクターを指している
    [bad_name] 名前が長すぎるか、英字・数字・アンダースコア以外の記号を含む
    [condition_unreadable] 条件を読めなかった
    [usual_taken] 読めなかったため通常の値を採用
    [limited] 最も近い限度に合わせたか、規則で引き上げた
    [unknown_word] その部分の語ではないため通常の値を採用
    [name_missing_or_taken] 名前がないか使用済みのため名前を付与
    [scene_change_at_gentle] 場面の転換、{ nodes-dial-gentle }では除外
    [over_follow_ups] ノードが持てる続きの上限を超えた
    [follow_up_of_follow_up] 続きの続きのさらに下の続き
    [wrong_type] 型の違う効果
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] 有効なノード数を超えた
    [over_drop] 削除できる名前の上限を超えた
    [not_asked] この実行では求めていない
    [quoted] 引用符を含んでいた
    [line_too_soon] 直前の2ターンのどちらかでセリフが示された
    [repeated] 削除する名前が重複
   *[other] { $why }
}
nodes-no-answer = 保存されていません
nodes-start-over = 最初からやり直す
nodes-start-over-ask = このチャットのすべての分岐でストーリー監督の状態を消去しますか？元に戻せません。
panel-as-an-assistant = アシスタントとしての性格
panel-kept-with-the-character = キャラクターとともに保存され、このキャラクターとのすべてのチャットで使われます。
panel-memory = 記憶
panel-move-up = 上へ移動
panel-move-down = 下へ移動
panel-in-speaking-order = 話す順
panel-options-for = { $name }のオプション
panel-user = { card-user-stand-in }
panel-new-persona = 新しいペルソナ…
panel-not-used-this-model = 使われません: このモデルは返信の長さを自分で決めます
panel-not-used-while-a = AIがツールを使っている間は使われません
panel-very-short = とても短い
panel-short = 短い
panel-medium = 普通
panel-long = 長い
panel-very-long = とても長い
panel-pause-between-replies = 返信の間隔
panel-seconds-when-they-reply = 秒単位。キャラクター同士で話している間だけ
panel-replies-in-a-row = 連続返信の回数
panel-by-themselves-then-they = 自動でこの回数返信して止まります
panel-reply-length = 返信の長さ
panel-small-tools-then-kept = AIが調べものや計算のために小さなプログラムを自分で書けます。書いたものはどのチャットでも使えます
panel-the-characters-bring-none = キャラクターはロアブックを持っていません。
panel-restore = 復元
panel-put-back-2 = { $name }を戻す
panel-left-out = このチャットでは使わない
panel-in-trash-2 = ゴミ箱内
panel-used-in-last-reply = 前回の返信で使用
panel-used-in-this-reply = この返信で使用
panel-memorized-from-last-reply = 前回の返信から記憶
panel-memorized-from-this-reply = この返信から記憶
panel-tools-used = 使ったツール
panel-lorebook-entries = ロアブックの項目
panel-memories = 記憶
panel-group-count = { $name } · { $count }
panel-show-all = すべて表示
panel-show-fewer = 表示を減らす
panel-call-not-allowed = 許可されず
panel-call-failed = 失敗
panel-call-stopped = 停止
panel-tool-dice = サイコロ
panel-tool-names = 新しい登場人物の名前
panel-tool-web-search = ウェブ検索
panel-tool-read-web-page = ウェブページ
panel-tool-list-files = ファイル一覧
panel-tool-read-file = ファイルの読み取り
panel-tool-write-file = ファイルの書き込み
panel-tool-run-command = コマンドの実行
panel-tool-coding-task = コーディングタスク
panel-tool-make-picture = 画像の作成
panel-tool-make-tool = ツールの作成
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Cardwave ヘルプ
panel-this-character-has-no = このキャラクターには画像がありません。
panel-show-portrait = キャラクターの画像を表示
panel-add-lorebook-to-chat = このチャットにロアブックを追加
panel-portrait-beside = チャットの横に
panel-remove-from-this-chat-2 = { $name }をこのチャットから外す
panel-remove-lorebook-from-this = ロアブック「{ $name }」をこのチャットから外す

## pictures (chat/pictures.ts)

pictures-open-the-picture = 画像を開く
pictures-change-prompt = 説明を編集
pictures-save-picture = 画像を保存
pictures-picture-options = 画像のオプション
pictures-prompt = 説明
pictures-make-again = もう一度作る

## split (chat/split.ts)

split-open-card-page = キャラクターページを開く
split-hide-card-editor = キャラクターページを隠す
split-card-editor = キャラクターページ
split-changes-are-used-from = 変更は次の返信から使われます
split-this-card-is-in = このキャラクターはゴミ箱にあります。

## stats (chat/stats.ts)

stats-chat-history = それまでのメッセージ
stats-story-director = ストーリー監督
stats-reply-statistics = この返信について
stats-context-used = AIが読める量のうち使われている分
stats-sent-to-the-ai = AIに送信・{ $count }トークン
stats-in-all = 合計{ $seconds }
stats-to-the-first-word = 最初の語まで{ $seconds }・{ $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = キャラクターたちは{ $asked }回返信して止まりました。
talk-go-on = 続ける

## title (chat-title.ts)

title-new-chat = 新しいチャット

## chat (companion/chat.ts)

chat-open-in-cardwave = Cardwaveで開く
chat-compact-chat = コンパニオンとチャット
chat-read-replies-aloud = 返信を読み上げる
chat-reading-start = これより前のメッセージはAIに送られなくなりました
chat-no-voice = 音声が設定されていません。設定 › 音声で選んでください
chat-the-card-has-no = このカードにはチャットできるキャラクターがいません。「キャラクターを変更」で別のキャラクターを選んでください。
chat-message = { $name }へのメッセージ

## main (companion/main.ts)

main-open-chat = チャットを開く
main-figure-hint = ダブルクリックでチャット、右クリックでその他
main-walk-around = 歩き回る
main-sit-still = じっと座る
main-change-character = キャラクターを変更
main-hide-until-tomorrow = 明日まで隠す
main-quit-companion = コンパニオンを閉じる

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = このコンピューターのフォルダー

## dom (dom.ts)

dom-text = { $name }：{ $reason }
dom-keep-all = すべての変更を残す
dom-chosen-by-you = あなたが選択
dom-address-copied = アドレスをコピーしました。
dom-the-browser-did-not = ここではコピーできませんでした。テキストを選択して Ctrl+C を押してください

## edit-form (edit-form.ts)

edit-form-from-to = { $least }〜{ $most }
edit-form-a-whole-number-from = { $least }以上の整数

## load (figures/load.ts)

load-this-figure-has-no = Cardwaveはこのフィギュアを動かせません。Mixamo、VRChat、Unity、Ready Player Me向けのフィギュアなら動かせます。

## format (format.ts)

format-today = 今日
format-comma = 、
format-day-at = { $day } { $time }
format-yesterday = 昨日
format-kb = { $kb } KB
format-seconds = { $seconds }秒

## downloaded (models/downloaded.ts)

downloaded-set-up = 設定
downloaded-not-set-up = 未設定 · ダウンロード { $size }
downloaded-ready = 準備完了 · { $name }
downloaded-remove = 削除
downloaded-remove-ask = このコンピューターから { $name } を削除しますか? 再び設定すると、もう一度ダウンロードされます。
downloaded-text = { $toLowerCase }を{ $action }
downloaded-local = このコンピューター上

## fit-models (models/fit-models.ts)

fit-models-cancel = { $name }をキャンセル
fit-models-download = { $name }をダウンロード
fit-models-model-menu-delete = モデルのメニュー：{ $name }を削除
fit-models-delete-this-model = このモデルをこのコンピューターから削除しますか？{ $size }が空きます。
fit-models-gb-of-memory = RAM { $round } GB・{ $folder }
fit-models-downloading = { $fits }・ダウンロード中 { $percent }%
fit-models-downloaded = { $fits }・ダウンロード済み
fit-models-model-deleted = モデル「{ $name }」を削除しました。

## images-setup (models/images-setup.ts)

images-setup-image-model = 画像モデル
images-not-set-up = キャラクターの画像 · 未設定

## kinds (models/kinds.ts)

kinds-chat-model = チャットモデル
kinds-models-from-all-your = すべてのプロバイダーの、文章を書くモデル。選んだモデルがチャットを書きます。どのプロバイダーのものでも構いません。
kinds-models-from-all-your-2 = すべてのプロバイダーの、文章を書くモデル。選んだモデルが補助モデルになります。どのプロバイダーのものでも構いません。
kinds-models-from-all-your-edits = すべてのプロバイダーの、文章を書くモデル。選んだモデルが編集モデルになります。どのプロバイダーのものでも構いません。
kinds-images-model = 画像モデル
kinds-models-from-all-your-3 = すべてのプロバイダーの、画像を作るモデル。選んだモデルが画像を作ります。どのプロバイダーのものでも構いません。
kinds-search-model = 検索モデル
kinds-models-on-this-computer = このコンピューター上とすべてのプロバイダーの、意味で文章を探すモデル。選んだモデルが検索をします。どこのものでも構いません。
kinds-models-on-this-computer-2 = このコンピューター上とすべてのプロバイダーの、メッセージを読み上げるモデル。選んだモデルがメッセージを読み上げます。どこのものでも構いません。
kinds-loading-models = モデルを読み込み中…
kinds-couldnt-load-the-models = モデルを読み込めませんでした。
kinds-search-the-models = モデルを検索
kinds-use-this-model = このモデルを使う
kinds-model = モデル
kinds-type-unknown = これができるかどうかは不明
kinds-this-computer = このコンピューターのプログラム
kinds-asking-the-provider = プロバイダーに問い合わせ中…
kinds-own-on-this-computer = { $own }・このコンピューター上
kinds-none-of-the-kind = これができるモデルを持つプロバイダーはありません。
kinds-not-offered-now = 現在は提供されていません

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = 別の言語を選ぶまでは、このコンピューターと同じ
language-line-follows-the-app = 変更するまでアプリの言語に従います

## models-group (models/models-group.ts)

models-group-not-configured = 未設定
models-group-no-longer-offered = プロバイダーはこのモデルの提供を終了しました。別のモデルを選んでください。

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = キーが保存されています
provider-form-asking-the-provider-for = プロバイダーにモデルの一覧を問い合わせ中…
provider-form-the-provider-lists-no = プロバイダーの一覧にモデルがありません。モデルの名前を、プロバイダーのサイトの表記どおりに入力してください。
provider-form-no-image-models = プロバイダーの一覧に、画像を作るモデルがありません。モデルの名前を、プロバイダーのサイトの表記どおりに入力してください。
provider-form-text = { $what }を{ $action }
provider-form-test-passed = ・テスト成功
provider-form-testing = ・テスト中…
provider-form-is-saved = ····{ $key_end }が保存されています
provider-form-or-type-the-models = { $listedCount }{ $have }。またはモデルの名前を、プロバイダーのサイトの表記どおりに入力してください。
provider-form-test-failed = テストに失敗しました：{ $failed }。キーとアドレスを確認してください。
provider-form-test-failed-own = テストに失敗しました：{ $failed }。別のモデルを選ぶか、このモデルをもう一度ダウンロードしてください。

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = 未ダウンロード
search-setup-ready = 準備完了
search-setup-on-this-computer-download = { $name }・このコンピューター上・ダウンロード{ $bytes }
search-setup-the-librarys-search-then = ライブラリの検索で、正確な言葉だけでなく内容からキャラクターを探せるようになります。
search-setup-reading-left = ・読み込み中、残り{ $left }
search-setup-reading-left-2 = 読み込み中・残り{ $left }

## find (shell/find.ts)

find-pages = ページ
find-messages = メッセージ
find-page = ページ

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = 「{ $asked }」は見つかりませんでした。
search-panel-show-all = { $count }件すべて表示
search-panel-open-in-a-new = 新しいタブで開く
search-panel-what = キャラクター、チャットとそのメッセージ、ロアブック、記憶、ドキュメント、ページ

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = 次のメッセージで、印をつけたメッセージから別の展開を試します。
chat-this-chat-is-in = このチャットはゴミ箱にあります。続けて書くには元に戻してください。
chat-hide-side-panel = サイドパネルを隠す
chat-show-side-panel = サイドパネルを表示
chat-show-card-editor = キャラクターページを表示
chat-set-up-a-model = モデルを設定
chat-the-characters-keep-replying = キャラクターたちが自動で返信を続けています：{ $talk_replies }回中{ $asked }回。

## chats (views/chats.ts)

chats-last-message = 最後のメッセージ
chats-date-started = 開始日
chats-no-chats-yet = チャットはまだありません。
chats-search-chats = チャットを検索
chats-couldnt-load = チャットを読み込めませんでした。
chats-chat-character-or-card = チャットやキャラクターを検索
chats-with = { $others }と一緒に
chats-from = キャラクターでは { $join }
chats-select = 選択
chats-select-chats = チャットを選択
chats-selected = { $count ->
   *[other] { $count }件を選択中
}
chats-select-all = すべて選択
chats-select-none = すべて解除
chats-select-first = 先にチャットを選択してください
chats-done-archived = { $count ->
   *[other] { $count }件のチャットをアーカイブしました。
}
chats-done-unarchived = { $count ->
   *[other] { $count }件のチャットをアーカイブから戻しました。
}
chats-done-trashed = { $count ->
   *[other] { $count }件のチャットをゴミ箱に移しました。
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = 元に戻せる地点
coding-task-put-the-folder-back = フォルダーを「{ $toLowerCase }」の状態に戻しますか？
coding-task-none-yet = まだありません
coding-task-changed-files = 変更されたファイル
coding-task-text = ・{ $stepSays }
coding-task-team-started = { $folder }・{ $team }チーム・{ $format }に開始・
coding-task-steps = ステップ
coding-task-undone = { $detail }・元に戻し済み

## documents (views/documents.ts)

documents-no-documents-yet-a = ドキュメントはまだありません。ここで追加するか、チャットで添付してください。
documents-needs-an-owner = ドキュメントはキャラクターかチャットに属します。先にどちらかを作成してください。
documents-what-they-are = AI は答えるときにこれらのファイルを読みます。キャラクターのものはそのキャラクターとのすべてのチャットで、チャットのものはそのチャットで。
documents-found-by-meaning-once = 検索を設定すると、AI が意味で合う部分を見つけます。
documents-set-up-search = 設定で検索を設定する
documents-no-document-found = ドキュメントが見つかりませんでした。
documents-search-documents = ドキュメントを検索
documents-name-chat-or-character = 名前、チャットまたはキャラクター
documents-document-deleted = ドキュメントを削除しました。
documents-for-the-character = キャラクター用：
documents-for-the-chat = チャット用：

## memories (views/memories.ts)

memories-nothing-remembered-yet = 記憶はまだありません。
memories-come-from-chats = 記憶はチャットから生まれます。Cardwaveは20メッセージごとに、各キャラクターが覚えておくべきことを残します。ここで変更や削除ができます。
memories-no-memory-found = 記憶が見つかりませんでした。
memories-search-memories = 記憶を検索
memories-text-chat-or-character = テキスト、チャットまたはキャラクター
memories-known-by = 知っている人
memories-known-by-hint = チャットの中でこれを知っていて、話題にできる人。
memories-you = あなた
memories-you-alone = あなた
memories-edit-memory = 記憶を編集
memories-memory-deleted = 記憶を削除しました。
memories-from-the-chat = ・チャット：
memories-from-your-chat-with = ・チャットの相手：
memories-because = 理由：{ $end }
memories-so = 結果：{ $end }

## dictation-setup (voice/dictation-setup.ts)


## make-voice (voice/make-voice.ts)

make-voice-my-voice = 私の声
make-voice-make-voice = 音声を作る
make-voice-choose-a-file = ファイルを選択
make-voice-record = 録音
make-voice-play-back = 再生
make-voice-record-again = もう一度録音
make-voice-the-recording-is-too = 録音が短すぎます：{ $SHORTEST }秒以上必要です。
make-voice-cardwave-cant-read-choose = Cardwaveは「{ $name }」を読み込めません。WAVまたはMP3ファイルを選んでください。
make-voice-recording = 録音
make-voice-a-short-recording-of = 一人がはっきり話している短い録音：10〜{ $LONGEST }秒。WAVまたはMP3。
make-voice-consent = 使えるのは自分の声か、声の複製にはっきり同意した人の声だけです。
make-voice-give-the-voice-a = 音声に名前をつけてください。

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = 録音から作成
voice-setup-on-this-computer-download = このコンピューター上・ダウンロード{ $bytes }
voice-setup-play-a-sample-of = { $name }のサンプルを再生
voice-setup-stop-the-sample-of = { $name }のサンプルを停止
voice-setup-messages-are-read-aloud = メッセージは英語で、このコンピューター上で読み上げられます。
voice-setup-use-this-voice = この音声を使う
voice-setup-hello-im-this-is = こんにちは、{ $name }です。メッセージを読み上げると、このように聞こえます。

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = 音声が応答しなくなりました。もう一度試すか、設定 › 音声で別の音声を選んでください。
voice-this-window-cannot-play = このウィンドウでは音を再生できません: { $reason }。このデバイスのサウンド出力を確認してください。

## Written by hand: plurals, conditions and numbers

client-backup-failed = バックアップを作成できませんでした。フォルダーに書き込めるか確認してから、もう一度お試しください。
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } / { NUMBER($size, useGrouping: "auto") }トークン
header-chat = チャット
header-chat-archived = チャットをアーカイブしました。
header-chat-unarchived = チャットをアーカイブから戻しました。
messages-tokens = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }トークン
  }
dom-texts-changed-by-ai = AIが{ $count ->
   *[other] { $count }件のテキスト
  }を変更しました
format-days-ago = { $count ->
   *[other] { $count }日前
  }
format-weeks-ago = { $count ->
   *[other] { $count }週間前
  }
format-months-ago = { $count ->
   *[other] { $count }か月前
  }
format-years-ago = { $count ->
   *[other] { $count }年前
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = このコンピューターで動きます
fit-models-too-large = このコンピューターには大きすぎます
fit-models-sized = { $size }・{ $says }
fit-models-used-for = { $fits }・{ $kinds }に使用
provider-form-models = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }個のモデル
  }
provider-form-listed = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }個のモデル
  }を表示
provider-form-listed-not-all = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }個のモデル
  }を表示。残りは読み込めませんでした
provider-form-have = （「{ $part }」を含むもの{ NUMBER($count, useGrouping: "auto") }個）
coding-task-verdict-passed = 監査役の判定：合格
coding-task-verdict-not-passed = 監査役の判定：不合格
documents-words = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }語
  }
memories-known-by-everyone = 全員が知っている
memories-known-by-these = { $names }が知っている
memories-known-by-nobody = 誰も知らない
lore-tools-entries-changed-by-ai = AIが{ $count ->
   *[other] { $count }件のエントリー
  }を変更しました
coding-failed-with-error = 失敗：{ $error }
coding-planner-doing = プランナー: { $what }
coding-step-doing = ステップ{ $begun }/{ $planned }・{ $who }：{ $what }
coding-worker = ワーカー { $number }
coding-plans = ステップを計画
coding-planned = { $steps ->
   *[other] { $steps }ステップを計画しました
  }
coding-fixes = 監査役が見つけた点を直します
coding-checks-step = ステップ{ $step }を確認
coding-checks-all = すべてのステップを確認し、テストを実行します
coding-verdict-tests = { $said }・{ $tests }
coding-show-plan = 計画を表示
coding-before-step = ステップ{ $step }の前
coding-before-fix = 修正の前
coding-looking-at-folder = フォルダーを確認中
coding-looking-at = { $target }を確認中
coding-reading = { $target }を読み込み中
coding-writing = { $target }を書き込み中
coding-running-command = 実行中：{ $target }
coding-installing = インストール中：{ $target }
coding-searching-web = ウェブを検索中：{ $target }
coding-files = { $files ->
   *[other] { $files }個のファイル
  }
coding-no-files-changed = 変更されたファイルはありません
coding-lines-files = { $lines }・{ $files }
coding-output-cut-off = （返信がモデルの長さの上限に達しました。）
coding-output-plan = 計画：
coding-output-tests = テスト：{ $command }
coding-output-refused = これは許可されませんでした。
coding-output-cut-text = …（{ $whole } 文字中 { $kept } 文字で切り詰め）
coding-output-empty-folder = フォルダーは空です。
coding-output-more = [ほか { $more } 件]
coding-output-wrote = { $path } に { $size } を書き込みました。
coding-output-no-results = 「{ $query }」の結果はありません。
coding-output-exit-code = 終了コード { $code }。
coding-output-stopped-after = { $seconds } 秒後に停止しました。
coding-output-drive-refused = （サンドボックスでは、どのコマンドもドライブを読めません。）
messages-copy-refused = ここではコピーできませんでした。テキストを選択して Ctrl+C を押してください
panel-book-persona = ペルソナ
panel-book-every-chat = すべてのチャット
stats-model = モデル
stats-response-time = 応答時間
stats-context = コンテキスト
stats-context-says = { $size }トークン中{ $used }を使用・残り{ $free }
documents-the-chat = チャット
models-download-recommended = キャラクターを内容で見つけます · { $size } のダウンロード · おすすめ
search-model-name = キャラクターを内容で見つけます
models-downloading = { $name }・ダウンロード中 { $percent }%
models-on-this-computer = { $name }・このコンピューター{ $reading }
voice-setup-voice-download = 返信を読み上げます · { $name }（{ $about }） · { $size } のダウンロード
voice-setup-downloading = ダウンロード中 { $percent }%
panel-persona-default = 新しいチャットで使用
panel-prompt-about = AIに渡す内容とその順番
panel-prompt-cards = { $name }（カードのもの）
panel-prompt-default-cards = デフォルト（カードのもの）
panel-prompt-each-own = 各キャラクター自身のもの
panel-who-you-are-in-this-chat = このチャットでのあなた
panel-use-in-this-chat = このチャットで使う
panel-click-a-reply = 返信をクリックすると、使われたものが表示されます。
chat-translate-offer = このキャラクターは{ $name }です。カードを翻訳しますか？
