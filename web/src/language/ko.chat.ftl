

## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = AI 팀
coding-open-task = 코딩 작업 열기
coding-undo-all = 모두 되돌리기
coding-put-the-folder-back = 폴더를 작업 전 상태로 되돌릴까요?
coding-add-an-export-of = 채팅을 Markdown으로 내보내는 기능을 테스트와 함께 추가해 줘.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/you/Projects/app
       *[other] C:\Users\you\Projects\app
    }
coding-start-a-coding-task = 코딩 작업 시작
coding-start = 시작
coding-goal = 목표
coding-a-checkpoint-is-kept = Cardwave는 단계마다 그 전에 폴더 사본을 남겨 두므로 어느 단계든 되돌릴 수 있어요.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = 이름이 불린 캐릭터가 답장
composer-the-character-named-in = 가장 최근 메시지에서 이름이 불린 캐릭터가 답장하고, 아무도 불리지 않았으면 다른 캐릭터 중 하나가 무작위로 답장해요.
composer-each-replies-in-turn = 차례대로 답장
composer-the-characters-reply-one = 캐릭터들이 옆 패널에 나온 순서대로 하나씩 답장해요.
composer-a-random-one-replies = 무작위로 한 명이 답장
composer-one-of-the-characters = 캐릭터 중 하나가 무작위로 답장해요. 마지막에 말한 캐릭터는 제외해요.
composer-keep-replying-by-themselves = 캐릭터끼리 계속 이야기하기
composer-write-for-me = 대신 써 주세요
composer-uses-what-you-typed = AI가 메시지를 써요. 입력한 내용은 방향을 잡아 주고 보내지지 않아요.
composer-improve = 내 메시지 다듬기
composer-rewrites-what-you-typed = 입력한 내용을 다시 써요
composer-attach-picture-or-document = 이미지나 문서 첨부
composer-ai-draws-a-picture = AI가 채팅에 그림을 그려요. 입력한 내용이 방향을 잡아 줘요
composer-joins-this-chat = 다른 캐릭터가 이 채팅에 들어와요
composer-add-or-write = 첨부하거나 AI에게 쓰게 하기
composer-message = 메시지
composer-send = 보내기
composer-writing-your-message = 메시지를 쓰는 중…
composer-who-replies = 답장하는 캐릭터: { $says }
composer-writes-every-reply = { $name } 캐릭터가 모든 답장을 써요.
composer-who-replies-group = 누가 답장할지
composer-joined-the-chat = { $name } 캐릭터가 채팅에 참여했어요.
composer-message-improved = 메시지를 다듬었어요.
composer-message-written-for-you = 메시지를 대신 썼어요.
composer-message-2 = { $whom }에게 메시지
composer-replies = { $name } 캐릭터가 답장
composer-remove-the-quote = 인용 삭제
composer-write-a-message-to-go = 인용과 함께 보낼 메시지를 쓰세요

## dictate (chat/dictate.ts)

dictate-dictate = 음성 입력
mic-none = 마이크를 찾지 못했어요. 마이크를 연결한 뒤 다시 시도하세요.
mic-not-allowed-desktop = Cardwave가 마이크를 쓸 수 없어요. 컴퓨터의 개인 정보 설정의 마이크에서 허용하세요.
mic-not-allowed-browser = 이 페이지가 마이크를 쓸 수 없어요. 브라우저의 이 사이트 설정에서 허용하세요.
mic-not-started = 마이크를 시작하지 못했어요. 마이크를 쓰는 다른 프로그램을 닫은 뒤 다시 시도하세요.
mic-not-offered = 이 주소에서는 브라우저가 마이크를 제공하지 않아요. Cardwave가 실행되는 컴퓨터에서 마이크를 쓰세요.
dictate-dictation-failed = 받아쓰기에 실패했어요: { $reason }. 다시 해 보세요.
dictate-writing-what-was-said = 말한 내용을 받아쓰는 중…
dictate-nothing-was-heard = 아무 소리도 들리지 않았어요.
dictate-stop-dictating = 음성 입력 중지

## header (chat/header.ts)

header-chat-title = 채팅 제목
header-the-title-was-not = 제목을 저장하지 못했어요: { $reason }. 다시 해 보세요.
header-automatic = 자동
header-automatic-sub = 쓴 내용에 따라 아래 모드 중 하나를 골라요
header-new-chat-with-these = 이 캐릭터들과 새 채팅
header-new-chat-with = 새 채팅 시작: { $name }
header-add-to-favourites = 즐겨찾기에 추가
header-remove-from-favourites = 즐겨찾기에서 삭제
header-chat-options = 채팅 옵션
header-with = 함께하는 캐릭터: { $join }

## messages (chat/messages.ts)

messages-ai = AI
messages-you-2 = 나
messages-writing = 쓰는 중…
messages-message-and-the-after = 메시지와 그 뒤의 { $after }을(를) 지웠어요.
messages-message-deleted = 메시지를 삭제했어요.
messages-branch-from-here = 여기서부터 다르게 해 보기
messages-edit-message = 메시지 편집
messages-quote = 인용
messages-stop-reading = 읽어 주기 중지
messages-read-aloud = 읽어 주기
messages-message-options = 메시지 옵션
messages-previous-version = 이전 버전
messages-next-version = 다음 버전
messages-write-again = 다시 쓰기
messages-continue-reply = 이 답장 이어 쓰기
messages-version-of = { $count }개 중 버전 { $at }
messages-delete-versions = 삭제, 모든 버전과 함께 ({ $count }개)
messages-delete-version = 이 버전 삭제
messages-continue-uses-what-you = 이 답장 이어 쓰기 · 입력 칸의 말이 방향을 정해요
messages-generate-reply = 답장 생성

## narration (narration.ts)

narration-show-pictures-from-the = 웹의 이미지 표시
narration-a-picture-from-another = 다른 웹사이트의 이미지를 숨겼어요. 불러오면 그 웹사이트가 채팅을 열었다는 것을 알게 돼요.
narration-you-can-change-this = 언제든 설정 › 모양에서 바꿀 수 있어요.

## panel (chat/panel.ts)

panel-in-trash = { " " }(휴지통에 있음)
panel-remove-from-this-chat = 이 채팅에서 빼기
panel-chat-details = 채팅 정보
panel-in-trash-locked = 휴지통에 있음: 바꾸려면 채팅을 복원하세요.
nodes-part = 스토리 감독
nodes-dial = 강도
nodes-dial-off = 끔
nodes-dial-gentle = 부드럽게
nodes-dial-balanced = 균형
nodes-dial-bold = 과감하게
nodes-dial-total-chaos = 완전한 혼돈
nodes-rhythm = 실행 빈도
nodes-rhythm-every1 = 매 답장
nodes-rhythm-every2 = 답장 2개마다
nodes-rhythm-every3 = 답장 3개마다
nodes-rhythm-every5 = 답장 5개마다
nodes-show = 하는 일 보기
nodes-none = 아직 스토리 감독 상태가 없습니다. 다음 답장에서 만들어집니다.
nodes-turn = 턴 { $turn }
nodes-goal = 목표: { $goal }
nodes-phase = 단계: { $phase }
nodes-scene = 장면: { $place }, { $time }; 있는 인물: { $present }
nodes-characters = 캐릭터
nodes-pool = 풀
nodes-node = { $kind } · 확률 { $chance } · 대기 { $wait } · 지속 { $lifetime } · { $quiet }까지 휴지
nodes-holds = 지금 충족
nodes-holds-not = 충족 안 됨
nodes-record = 그 턴
nodes-roll = 확률로 굴림 { $likelihood } (기본 확률 { $rate }, 압력 { $pressure }): { $won ->
    [yes] 성공
    [no] 실패
   *[other] { $won }
}
nodes-roll-second = 확률로 두 번째 굴림 { $likelihood }: { $won ->
    [yes] 성공
    [no] 실패
   *[other] { $won }
}
nodes-ready = 준비됨: { $nodes }
nodes-ready-none = 준비됨: 없음
nodes-drawn = 뽑힘: { $node }
nodes-drawn-none = 뽑힘: 없음
nodes-fired = 발동: { $nodes }
nodes-effects = { $node } 변경: { $changes }
nodes-effects-none = { $node } 변경 없음
nodes-effect-know = { $topic } 앎: { $value } (확신 { $sure })
nodes-effect-flag = 플래그 { $name }: { $value }
nodes-effect-event = 사건 기록: { $line }
nodes-effect-goal = 목표: { $goal }
nodes-effect-phase = 단계: { $phase }
nodes-effect-scene = 장면이 바뀜
nodes-phase-ended = 단계가 끝남
nodes-scene-ended = 장면이 바뀜
nodes-follow-ups = 추가된 후속: { $nodes }
nodes-pushed-out = 밀려남: { $nodes }
nodes-not-applied = 적용되지 않음: { $changes }
nodes-dropped-no-character = { $character }은(는) 채팅에 없음
nodes-dropped-locked = { $emotion } 잠김
nodes-dropped-flags-full = 플래그 { $name }: 새 플래그를 둘 자리가 없음
nodes-block = 보낸 그대로의 블록
nodes-block-none = 보낸 것 없음
nodes-answer = 감독의 응답
nodes-not-due = 이번 턴은 실행 차례가 아님
nodes-setup-run = 설정 실행
nodes-outcome = { $outcome ->
    [ran] 실행됨
    [failed] 실패: 호출이 실패함
    [timed_out] 실패: 시간 초과
    [unreadable] 실패: 응답을 읽을 수 없음
    [cut] 실패: 응답이 잘림
    [played_again] 다시 재생: 보관된 응답
   *[other] { $outcome }
}
nodes-unread = 읽을 수 없었던 이유: { $why ->
    [no_object] JSON 객체가 없음
    [not_json] 객체가 올바른 JSON이 아님
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] 수정됨
    [refused] 거부됨
    [dropped] 버려짐
    [cut] 잘림
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] 이 부분을 가진 답은 없음
    [not_a_list] 목록이 아님
    [not_a_text] 텍스트가 아님
    [not_true_or_false] 참도 거짓도 아님
    [not_an_object] 객체가 아님
    [unreadable] 형식을 읽을 수 없음
    [not_a_phase] 단계가 아님
    [not_a_time_of_day] 시간대가 아님
    [not_in_pool] 풀에 이 이름의 노드가 없음
    [no_text] 텍스트가 없음
    [condition_not_a_text] 조건이 텍스트가 아님
    [not_a_value] 노드가 바꿀 수 있는 값이 아님
    [not_a_flag] 채팅이나 캐릭터의 플래그가 아님
    [unknown_name] 어떤 조건도 읽을 수 없는 것을 가리킴
    [no_character] 채팅에 없는 캐릭터를 가리킴
    [bad_name] 이름이 너무 길거나 문자, 숫자, 밑줄 외의 기호가 있음
    [condition_unreadable] 조건을 읽을 수 없음
    [usual_taken] 읽을 수 없어 기본값을 씀
    [limited] 가장 가까운 한계로 맞추거나 규칙에 따라 올림
    [unknown_word] 그 부분의 단어가 아니어서 기본값을 씀
    [name_missing_or_taken] 이름이 없거나 이미 있어 이름을 붙임
    [scene_change_at_gentle] 장면 전환, { nodes-dial-gentle }에서는 뺌
    [over_follow_ups] 노드가 가질 수 있는 후속의 최대치를 넘음
    [follow_up_of_follow_up] 후속의 후속 아래의 후속
    [wrong_type] 잘못된 형식의 효과
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] 허용된 노드 수를 넘음
    [over_drop] 제거할 이름의 최대치를 넘음
    [not_asked] 이번 실행에서 요청하지 않음
    [quoted] 따옴표가 들어 있었음
    [line_too_soon] 앞선 두 턴 중 하나에서 대사가 나옴
    [repeated] 제거할 이름이 다시 나옴
   *[other] { $why }
}
nodes-no-answer = 저장된 것 없음
nodes-start-over = 처음부터 다시
nodes-start-over-ask = 이 채팅의 모든 갈래에서 스토리 감독 상태를 지울까요? 되돌릴 수 없습니다.
panel-as-an-assistant = 어시스턴트일 때의 성격
panel-kept-with-the-character = 캐릭터와 함께 보관되어 이 캐릭터와의 모든 채팅에 쓰여요.
panel-memory = 기억
panel-move-up = 위로 이동
panel-move-down = 아래로 이동
panel-in-speaking-order = 말하는 순서대로
panel-options-for = { $name } 옵션
panel-user = { card-user-stand-in }
panel-new-persona = 새 페르소나…
panel-not-used-this-model = 쓰이지 않음: 이 모델은 답장 길이를 스스로 정해요
panel-not-used-while-a = AI가 도구를 쓰는 동안에는 쓰이지 않아요
panel-very-short = 아주 짧게
panel-short = 짧게
panel-medium = 보통
panel-long = 길게
panel-very-long = 아주 길게
panel-pause-between-replies = 답장 사이 간격
panel-seconds-when-they-reply = 초 단위. 캐릭터끼리 이야기하는 동안에만
panel-replies-in-a-row = 연속 답장 수
panel-by-themselves-then-they = 알아서 답장한 뒤 멈춰요
panel-reply-length = 답장 길이
panel-small-tools-then-kept = AI가 찾아보거나 계산하려고 작은 프로그램을 직접 쓸 수 있어요. 쓴 프로그램은 모든 채팅에서 계속 쓸 수 있어요
panel-the-characters-bring-none = 캐릭터들이 가져온 로어북이 없어요.
panel-restore = 복원
panel-put-back-2 = { $name } 되돌리기
panel-left-out = 이 채팅에서는 쓰지 않음
panel-in-trash-2 = 휴지통에 있음
panel-used-in-last-reply = 마지막 답장에 사용됨
panel-used-in-this-reply = 이 답장에 사용됨
panel-memorized-from-last-reply = 마지막 답장에서 기억함
panel-memorized-from-this-reply = 이 답장에서 기억함
panel-tools-used = 사용한 도구
panel-lorebook-entries = 로어북 항목
panel-memories = 기억
panel-group-count = { $name } · { $count }
panel-show-all = 모두 보기
panel-show-fewer = 간단히 보기
panel-call-not-allowed = 허용되지 않음
panel-call-failed = 실패
panel-call-stopped = 중지됨
panel-tool-dice = 주사위
panel-tool-names = 새 등장인물의 이름
panel-tool-web-search = 웹 검색
panel-tool-read-web-page = 웹 페이지
panel-tool-list-files = 파일 목록
panel-tool-read-file = 파일 읽기
panel-tool-write-file = 파일 쓰기
panel-tool-run-command = 명령 실행
panel-tool-coding-task = 코딩 작업
panel-tool-make-picture = 그림 만들기
panel-tool-make-tool = 도구 만들기
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Cardwave 도움말
panel-this-character-has-no = 이 캐릭터에는 이미지가 없어요.
panel-show-portrait = 캐릭터 이미지 보기
panel-add-lorebook-to-chat = 이 채팅에 로어북 추가
panel-portrait-beside = 채팅 옆에
panel-remove-from-this-chat-2 = 이 채팅에서 { $name } 빼기
panel-remove-lorebook-from-this = 이 채팅에서 로어북 { $name } 빼기

## pictures (chat/pictures.ts)

pictures-open-the-picture = 이미지 열기
pictures-change-prompt = 설명 편집
pictures-save-picture = 이미지 저장
pictures-picture-options = 이미지 옵션
pictures-prompt = 설명
pictures-make-again = 다시 만들기

## split (chat/split.ts)

split-open-card-page = 캐릭터 페이지 열기
split-hide-card-editor = 캐릭터 페이지 숨기기
split-card-editor = 캐릭터 페이지
split-changes-are-used-from = 변경 사항은 다음 답장부터 적용돼요
split-this-card-is-in = 이 캐릭터는 휴지통에 있어요.

## stats (chat/stats.ts)

stats-chat-history = 이전 메시지
stats-story-director = 스토리 디렉터
stats-reply-statistics = 이 답장에 대해
stats-context-used = AI가 읽을 수 있는 양 중 쓰인 만큼
stats-sent-to-the-ai = AI에 보냄 · 토큰 { $count }개
stats-in-all = 전체 { $seconds }
stats-to-the-first-word = 첫 단어까지 { $seconds } · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = 캐릭터들이 답장 { $asked }개 후에 멈췄어요.
talk-go-on = 계속하기

## title (chat-title.ts)

title-new-chat = 새 채팅

## chat (companion/chat.ts)

chat-open-in-cardwave = Cardwave에서 열기
chat-compact-chat = 컴패니언과 채팅
chat-read-replies-aloud = 답장 읽어 주기
chat-reading-start = 이전 메시지는 더 이상 AI에 전송되지 않습니다
chat-no-voice = 설정된 음성이 없습니다. 설정 › 음성에서 선택하세요
chat-the-card-has-no = 이 카드에는 채팅할 캐릭터가 없어요. '캐릭터 바꾸기'로 다른 캐릭터를 고르세요.
chat-message = { $name }에게 메시지

## main (companion/main.ts)

main-open-chat = 채팅 열기
main-figure-hint = 더블클릭하여 채팅, 오른쪽 클릭하여 더 보기
main-walk-around = 돌아다니기
main-sit-still = 가만히 앉아 있기
main-change-character = 캐릭터 바꾸기
main-hide-until-tomorrow = 내일까지 숨기기
main-quit-companion = 컴패니언 닫기

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = 이 컴퓨터의 폴더

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = 모든 변경 유지
dom-chosen-by-you = 직접 선택함
dom-address-copied = 주소를 복사했어요.
dom-the-browser-did-not = 여기서는 복사할 수 없었어요. 텍스트를 선택하고 Ctrl+C를 누르세요

## edit-form (edit-form.ts)

edit-form-from-to = { $least }~{ $most }
edit-form-a-whole-number-from = { $least } 이상의 정수

## load (figures/load.ts)

load-this-figure-has-no = Cardwave가 이 피규어를 움직일 수 없어요. Mixamo, VRChat, Unity, Ready Player Me용으로 만든 피규어는 움직일 수 있어요.

## format (format.ts)

format-today = 오늘
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = 어제
format-kb = { $kb } KB
format-seconds = { $seconds }초

## downloaded (models/downloaded.ts)

downloaded-set-up = 설정
downloaded-not-set-up = 설정 안 됨 · 다운로드 { $size }
downloaded-ready = 준비됨 · { $name }
downloaded-remove = 제거
downloaded-remove-ask = 이 컴퓨터에서 { $name }을(를) 제거할까요? 다시 설정하면 다시 다운로드돼요.
downloaded-text = { $toLowerCase } { $action }
downloaded-local = 이 컴퓨터에서 실행

## fit-models (models/fit-models.ts)

fit-models-cancel = { $name } 취소
fit-models-download = { $name } 다운로드
fit-models-model-menu-delete = 모델 메뉴: { $name } 삭제
fit-models-delete-this-model = 이 모델을 이 컴퓨터에서 삭제할까요? { $size }가 확보돼요.
fit-models-gb-of-memory = RAM { $round } GB · { $folder }
fit-models-downloading = { $fits } · 다운로드 중 { $percent }%
fit-models-downloaded = { $fits } · 다운로드됨
fit-models-model-deleted = “{ $name }” 모델을 삭제했어요.

## images-setup (models/images-setup.ts)

images-setup-image-model = 이미지 모델
images-not-set-up = 캐릭터 그림 · 설정 안 됨

## kinds (models/kinds.ts)

kinds-chat-model = 채팅 모델
kinds-models-from-all-your = 모든 제공자의 글을 쓰는 모델. 고른 모델이 어느 제공자의 것이든 채팅을 써요.
kinds-models-from-all-your-2 = 모든 제공자의 글을 쓰는 모델. 고른 모델이 어느 제공자의 것이든 도우미 모델이 돼요.
kinds-models-from-all-your-edits = 모든 제공자의 글을 쓰는 모델. 고른 모델이 어느 제공자의 것이든 편집 모델이 돼요.
kinds-images-model = 이미지 모델
kinds-models-from-all-your-3 = 모든 제공자의 그림을 만드는 모델. 고른 모델이 어느 제공자의 것이든 그림을 만들어요.
kinds-search-model = 검색 모델
kinds-models-on-this-computer = 이 컴퓨터와 모든 제공자의, 뜻으로 글을 찾는 모델. 고른 모델이 어디의 것이든 검색을 맡아요.
kinds-models-on-this-computer-2 = 이 컴퓨터와 모든 제공자의, 메시지를 소리 내어 읽는 모델. 고른 모델이 어디의 것이든 메시지를 읽어 줘요.
kinds-loading-models = 모델을 불러오는 중…
kinds-couldnt-load-the-models = 모델을 불러오지 못했어요.
kinds-search-the-models = 모델 검색
kinds-use-this-model = 이 모델 사용
kinds-model = 모델
kinds-type-unknown = 이 작업을 할 수 있는지 알 수 없음
kinds-this-computer = 이 컴퓨터의 프로그램
kinds-asking-the-provider = 제공자에게 묻는 중…
kinds-own-on-this-computer = { $own } · 이 컴퓨터에 있음
kinds-none-of-the-kind = 이 일을 할 수 있는 모델을 가진 제공자가 없습니다.
kinds-not-offered-now = 지금은 제공되지 않음

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = 다른 언어를 고를 때까지 이 컴퓨터와 같아요
language-line-follows-the-app = 바꾸기 전까지 앱의 언어를 따라요

## models-group (models/models-group.ts)

models-group-not-configured = 설정 안 됨
models-group-no-longer-offered = 제공업체가 더 이상 이 모델을 제공하지 않아요. 다른 모델을 골라 주세요.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = 키가 저장되어 있어요
provider-form-asking-the-provider-for = 제공자에게 모델 목록을 묻는 중…
provider-form-the-provider-lists-no = 제공자가 알려 준 모델이 없어요. 모델 이름을 제공자 사이트에 적힌 그대로 입력하세요.
provider-form-no-image-models = 제공자가 알려 준 모델 중에 그림을 만드는 모델이 없어요. 모델 이름을 제공자 사이트에 적힌 그대로 입력하세요.
provider-form-text = { $what } { $action }
provider-form-test-passed = { " " }· 테스트 통과
provider-form-testing = { " " }· 테스트 중…
provider-form-is-saved = ····{ $key_end } 키가 저장되어 있어요
provider-form-or-type-the-models = { $listedCount }{ $have }. 또는 모델 이름을 제공자 사이트에 적힌 그대로 입력하세요.
provider-form-test-failed = 테스트 실패: { $failed }. 키와 주소를 확인하세요.
provider-form-test-failed-own = 테스트 실패: { $failed }. 다른 모델을 고르거나 이 모델을 다시 내려받으세요.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = 다운로드 안 됨
search-setup-ready = 준비됨
search-setup-on-this-computer-download = { $name } · 이 컴퓨터에서 실행 · { $bytes } 다운로드
search-setup-the-librarys-search-then = 그러면 라이브러리 검색이 정확히 같은 단어뿐 아니라 내용으로도 캐릭터를 찾아요.
search-setup-reading-left = { " " }· 읽는 중, { $left }개 남음
search-setup-reading-left-2 = 읽는 중 · { $left }개 남음

## find (shell/find.ts)

find-pages = 페이지
find-messages = 메시지
find-page = 페이지

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = “{ $asked }” 검색 결과가 없어요.
search-panel-show-all = { $count }개 모두 보기
search-panel-open-in-a-new = 새 탭에서 열기
search-panel-what = 캐릭터, 채팅과 메시지, 로어북, 기억, 문서, 페이지

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = 다음 메시지는 표시한 메시지부터 다르게 이어져요.{ " " }
chat-this-chat-is-in = 이 채팅은 휴지통에 있어요. 계속 쓰려면 복원하세요.
chat-hide-side-panel = 옆 패널 숨기기
chat-show-side-panel = 옆 패널 보기
chat-show-card-editor = 캐릭터 페이지 보기
chat-set-up-a-model = 모델 설정
chat-the-characters-keep-replying = 캐릭터들이 알아서 계속 답장하고 있어요: 답장 { $talk_replies }개 중 { $asked }개.{ " " }

## chats (views/chats.ts)

chats-last-message = 마지막 메시지
chats-date-started = 시작한 날짜
chats-no-chats-yet = 아직 채팅이 없어요.
chats-search-chats = 채팅 검색
chats-couldnt-load = 채팅을 불러오지 못했어요.
chats-chat-character-or-card = 채팅 또는 캐릭터 찾기
chats-with = 함께하는 캐릭터: { $others }
chats-from = 캐릭터에서의 이름: { $join }
chats-select = 선택
chats-select-chats = 채팅 선택
chats-selected = { $count ->
   *[other] { $count }개 선택됨
}
chats-select-all = 모두 선택
chats-select-none = 모두 해제
chats-select-first = 먼저 채팅을 선택하세요
chats-done-archived = { $count ->
   *[other] 채팅 { $count }개를 보관했어요.
}
chats-done-unarchived = { $count ->
   *[other] 채팅 { $count }개의 보관을 해제했어요.
}
chats-done-trashed = { $count ->
   *[other] 채팅 { $count }개를 휴지통으로 옮겼어요.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = 되돌릴 지점
coding-task-put-the-folder-back = 폴더를 “{ $toLowerCase }” 상태로 되돌릴까요?
coding-task-none-yet = 아직 없음
coding-task-changed-files = 바뀐 파일
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · { $team } 팀 · { $format } 시작 ·{ " " }
coding-task-steps = 단계
coding-task-undone = { $detail } · 되돌림

## documents (views/documents.ts)

documents-no-documents-yet-a = 아직 문서가 없어요. 여기서 추가하거나 채팅에서 첨부하세요.
documents-needs-an-owner = 문서는 캐릭터나 채팅에 속해요. 먼저 둘 중 하나를 만드세요.
documents-what-they-are = AI는 답할 때 이 파일들을 읽어요. 캐릭터의 파일은 그 캐릭터와의 모든 채팅에서, 채팅의 파일은 그 채팅에서요.
documents-found-by-meaning-once = 검색을 설정하면 AI가 의미로 알맞은 부분을 찾아요.
documents-set-up-search = 설정에서 검색 설정하기
documents-no-document-found = 찾은 문서가 없어요.
documents-search-documents = 문서 검색
documents-name-chat-or-character = 이름, 채팅 또는 캐릭터
documents-document-deleted = 문서를 삭제했어요.
documents-for-the-character = 캐릭터용{ " " }
documents-for-the-chat = 채팅용{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = 아직 기억한 것이 없어요.
memories-come-from-chats = 기억은 채팅에서 만들어져요. 메시지 20개마다 Cardwave가 각 캐릭터가 기억해야 할 것을 남겨요. 여기서 바꾸거나 삭제할 수 있어요.
memories-no-memory-found = 찾은 기억이 없어요.
memories-search-memories = 기억 검색
memories-text-chat-or-character = 내용, 채팅 또는 캐릭터
memories-known-by = 아는 사람
memories-known-by-hint = 채팅에서 이것을 알고 꺼낼 수 있는 사람이에요.
memories-you = 나
memories-you-alone = 나
memories-edit-memory = 기억 편집
memories-memory-deleted = 기억을 삭제했어요.
memories-from-the-chat = { " " }· 채팅:{ " " }
memories-from-your-chat-with = { " " }· 채팅 상대:{ " " }
memories-because = 이유: { $end }
memories-so = 결과: { $end }

## dictation-setup (voice/dictation-setup.ts)


## make-voice (voice/make-voice.ts)

make-voice-my-voice = 내 목소리
make-voice-make-voice = 음성 만들기
make-voice-choose-a-file = 파일 선택
make-voice-record = 녹음
make-voice-play-back = 들어 보기
make-voice-record-again = 다시 녹음
make-voice-the-recording-is-too = 녹음이 너무 짧아요: 최소 { $SHORTEST }초가 필요해요.
make-voice-cardwave-cant-read-choose = Cardwave가 “{ $name }” 파일을 읽을 수 없어요. WAV 또는 MP3 파일을 선택하세요.
make-voice-recording = 녹음
make-voice-a-short-recording-of = 한 사람이 또렷하게 말하는 짧은 녹음: 10~{ $LONGEST }초. WAV 또는 MP3.
make-voice-consent = 자신의 목소리나, 목소리 복제에 명시적으로 동의한 사람의 목소리만 사용하세요.
make-voice-give-the-voice-a = 음성에 이름을 붙이세요.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = 내 녹음으로 만듦
voice-setup-on-this-computer-download = 이 컴퓨터에서 실행 · { $bytes } 다운로드
voice-setup-play-a-sample-of = { $name } 샘플 재생
voice-setup-stop-the-sample-of = { $name } 샘플 중지
voice-setup-messages-are-read-aloud = 메시지를 이 컴퓨터에서 영어로 읽어 줘요.
voice-setup-use-this-voice = 이 음성 사용
voice-setup-hello-im-this-is = 안녕하세요, { $name } 음성이에요. 메시지를 읽어 줄 때 이렇게 들려요.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = 음성이 응답하지 않아요. 다시 해 보거나 설정 › 음성에서 다른 음성을 고르세요.
voice-this-window-cannot-play = 이 창에서는 소리를 재생할 수 없어요: { $reason }. 이 기기의 사운드 출력을 확인하세요.

## Written by hand: plurals, conditions and numbers

client-backup-failed = 백업을 만들지 못했어요. 폴더에 쓸 수 있는지 확인한 뒤 다시 해 보세요.
composer-tokens-of = 토큰 { NUMBER($size, useGrouping: "auto") }개 중 { NUMBER($used, useGrouping: "auto") }개
header-chat = 채팅
header-chat-archived = 채팅을 보관했어요.
header-chat-unarchived = 채팅을 보관함에서 꺼냈어요.
messages-tokens = { $count ->
   *[other] 토큰 { NUMBER($count, useGrouping: "auto") }개
  }
dom-texts-changed-by-ai = AI가 바꾼 텍스트 { $count ->
   *[other] { $count }개
  }
format-days-ago = { $count ->
   *[other] { $count }일 전
  }
format-weeks-ago = { $count ->
   *[other] { $count }주 전
  }
format-months-ago = { $count ->
   *[other] { $count }개월 전
  }
format-years-ago = { $count ->
   *[other] { $count }년 전
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = 이 컴퓨터에서 실행 가능
fit-models-too-large = 이 컴퓨터에는 너무 큼
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · 용도: { $kinds }
provider-form-models = { $count ->
   *[other] 모델 { NUMBER($count, useGrouping: "auto") }개
  }
provider-form-listed = { $count ->
   *[other] 모델 { NUMBER($count, useGrouping: "auto") }개
  } 표시
provider-form-listed-not-all = { $count ->
   *[other] 모델 { NUMBER($count, useGrouping: "auto") }개
  } 표시, 나머지는 불러오지 못했어요
provider-form-have = ; “{ $part }” 포함 { NUMBER($count, useGrouping: "auto") }개
coding-task-verdict-passed = 감사자의 판정: 통과
coding-task-verdict-not-passed = 감사자의 판정: 통과 못 함
documents-words = { $count ->
   *[other] { NUMBER($count, useGrouping: "auto") }단어
  }
memories-known-by-everyone = 모두가 알아요
memories-known-by-these = 아는 사람: { $names }
memories-known-by-nobody = 아무도 몰라요
lore-tools-entries-changed-by-ai = AI가 바꾼 항목 { $count ->
   *[other] { $count }개
  }
coding-failed-with-error = 실패: { $error }
coding-planner-doing = 플래너: { $what }
coding-step-doing = { $planned }단계 중 { $begun }단계 · { $who }: { $what }
coding-worker = 워커 { $number }
coding-plans = 단계를 계획해요
coding-planned = { $steps ->
   *[other] { $steps }단계를 계획했어요
  }
coding-fixes = 감사자가 찾은 것을 고쳐요
coding-checks-step = { $step }단계를 확인해요
coding-checks-all = 모든 단계를 확인하고 테스트를 실행해요
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = 계획 보기
coding-before-step = { $step }단계 전
coding-before-fix = 수정 전
coding-looking-at-folder = 폴더를 살펴보는 중
coding-looking-at = 살펴보는 중: { $target }
coding-reading = 읽는 중: { $target }
coding-writing = 쓰는 중: { $target }
coding-running-command = 실행 중: { $target }
coding-installing = 설치 중: { $target }
coding-searching-web = 웹 검색 중: { $target }
coding-files = { $files ->
   *[other] 파일 { $files }개
  }
coding-no-files-changed = 바뀐 파일 없음
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (답장이 모델의 길이 한도에 닿았어요.)
coding-output-plan = 계획:
coding-output-tests = 테스트: { $command }
coding-output-refused = 이 작업을 허용하지 않았어요.
coding-output-cut-text = … ({ $whole }자 중 { $kept }자에서 잘림)
coding-output-empty-folder = 폴더가 비어 있어요.
coding-output-more = [{ $more }개 더]
coding-output-wrote = { $path }에 { $size }를 썼어요.
coding-output-no-results = “{ $query }”에 대한 결과가 없어요.
coding-output-exit-code = 종료 코드 { $code }.
coding-output-stopped-after = { $seconds }초 뒤에 멈췄어요.
coding-output-drive-refused = (샌드박스에서는 어떤 명령도 드라이브를 읽을 수 없어요.)
messages-copy-refused = 여기서는 복사할 수 없었어요. 텍스트를 선택하고 Ctrl+C를 누르세요
panel-book-persona = 페르소나
panel-book-every-chat = 모든 채팅
stats-model = 모델
stats-response-time = 응답 시간
stats-context = 컨텍스트
stats-context-says = 토큰 { $size }개 중 { $used }개 사용 · { $free }개 남음
documents-the-chat = 채팅
models-download-recommended = 캐릭터를 내용으로 찾아요 · { $size } 다운로드 · 추천
search-model-name = 캐릭터를 내용으로 찾아요
models-downloading = { $name } · 다운로드 중 { $percent }%
models-on-this-computer = { $name } · 이 컴퓨터{ $reading }
voice-setup-voice-download = 답장을 소리 내어 읽어요 · { $name } ({ $about }) · { $size } 다운로드
voice-setup-downloading = 다운로드 중 { $percent }%
panel-persona-default = 새 채팅에 사용
panel-prompt-about = AI에게 주는 내용과 그 순서
panel-prompt-cards = { $name } (카드의 것)
panel-prompt-default-cards = 기본 (카드의 것)
panel-prompt-each-own = 각 캐릭터의 것
panel-who-you-are-in-this-chat = 이 채팅에서의 나
panel-use-in-this-chat = 이 채팅에서 사용
panel-click-a-reply = 답장을 클릭하면 무엇을 사용했는지 볼 수 있어요.
chat-translate-offer = 이 캐릭터는 { $name }로 되어 있습니다. 카드를 번역할까요?
