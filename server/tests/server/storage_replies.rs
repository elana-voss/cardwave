//! The storage of replies: one written while another is, a reply ended or removed, and what the prompt of each held.

use crate::common;

use crate::common::{Scratch, chat_with_mira, reply, texts, user, writing};
use cw_accounts::users;
use cw_chat::chats;

fn busy(refused: anyhow::Error) -> bool {
    cw_core::coded(&refused).is_some_and(|fail| fail.code == cw_core::Code::ChatBusy)
}

#[test]
fn a_reply_that_ends_without_text_is_removed() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    let asked = chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let head = || chats::get(db, me, chat_id).unwrap().unwrap().head_id;

    // With text it is a complete message; nobody else can end it.
    let half = chats::append(db, me, chat_id, &writing("")).unwrap();
    let sam = users::create(db, "sam").unwrap();
    assert!(chats::finish_reply(db, sam, half, "The causeway", None, Some(asked), true).is_err());
    let done = chats::finish_reply(db, me, half, "The causeway", None, Some(asked), true)
        .unwrap()
        .unwrap();
    assert_eq!(
        (done.message.content.as_str(), done.message.complete, head()),
        ("The causeway", true, Some(half))
    );

    // Without text it is gone, and the chat is back where it was.
    chats::set_head(db, me, chat_id, asked).unwrap();
    let empty = chats::append(db, me, chat_id, &writing("")).unwrap();
    assert!(
        chats::finish_reply(db, me, empty, " \n", None, Some(asked), true)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        (head(), chats::swipes(db, me, half).unwrap().len()),
        (Some(asked), 1)
    );

    // Ended once, it cannot be ended again.
    assert!(chats::finish_reply(db, me, half, "", None, Some(asked), true).is_err());
    assert_eq!(chats::swipes(db, me, half).unwrap().len(), 1);
}

#[test]
fn a_chat_takes_nothing_else_while_a_reply_is_generated() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    let asked = chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let first = chats::append(db, me, chat_id, &reply("The causeway.")).unwrap();
    let half = chats::add_swipe(db, me, first, "", false).unwrap();

    assert!(chats::append(db, me, chat_id, &user("Hello?")).is_err_and(busy));
    assert!(chats::add_swipe(db, me, first, "The tide.", true).is_err_and(busy));
    assert!(chats::set_head(db, me, chat_id, asked).is_err_and(busy));
    assert!(chats::show_branch(db, me, chat_id, first).is_err_and(busy));
    assert!(chats::set_content(db, me, half, "Mine.").is_err_and(busy));
    // Another chat is not held up, and what is there can still be corrected.
    let other = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, other, &user("And you?")).unwrap();
    chats::set_content(db, me, asked, "Why tonight of all nights?").unwrap();

    // Only the reply's own text grows, and only until it has ended.
    chats::write_reply(db, me, half, "The").unwrap();
    chats::write_reply(db, me, half, " ti").unwrap();
    assert!(chats::write_reply(db, me, first, "No.").is_err());
    assert_eq!(
        chats::path(db, me, chat_id)
            .unwrap()
            .last()
            .unwrap()
            .content,
        "The ti"
    );
    chats::finish_reply(db, me, half, "The tide.", None, Some(first), true)
        .unwrap()
        .unwrap();
    assert!(chats::write_reply(db, me, half, "The tide. And").is_err());
    chats::set_content(db, me, half, "The tide!").unwrap();
    chats::set_head(db, me, chat_id, first).unwrap();
    chats::append(db, me, chat_id, &user("Hello?")).unwrap();

    // A reply that nothing writes any more is ended when asked for, like one
    // cut off by a restart; the user stopped it, so it does not say it broke off.
    let lost = chats::append(db, me, chat_id, &writing("")).unwrap();
    chats::write_reply(db, me, lost, "Hel").unwrap();
    let sam = users::create(db, "sam").unwrap();
    assert!(chats::finish_abandoned(db, sam, chat_id).is_err());
    let ended = chats::finish_abandoned(db, me, chat_id).unwrap();
    assert!(
        matches!(&ended[..], [(id, Some(kept))] if *id == lost && kept.message.complete && kept.ending == chats::Ending::Whole)
    );
    assert!(chats::finish_abandoned(db, me, chat_id).unwrap().is_empty());
    chats::append(db, me, chat_id, &user("Hello again?")).unwrap();
}

#[test]
fn a_reply_cut_off_by_a_restart_with_words_is_unread() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    chats::append(db, me, chat_id, &writing("The cause")).unwrap();
    let other = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, other, &user("And you?")).unwrap();
    chats::append(db, me, other, &writing("")).unwrap();

    chats::finish_interrupted(db).unwrap();
    // `seen` answers whether the chat was unread.
    assert!(chats::seen(db, me, chat_id).unwrap());
    assert!(!chats::seen(db, me, other).unwrap());
}

#[test]
fn replies_cut_off_by_a_restart_are_ended() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let half = chats::append(db, me, chat_id, &writing("The cause")).unwrap();
    let other = chat_with_mira(&scratch, None, 0);
    let asked = chats::append(db, me, other, &user("And you?")).unwrap();
    chats::append(db, me, other, &writing("")).unwrap();
    // Another version of a reply that got no further than a line end.
    let third = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, third, &user("Go on.")).unwrap();
    let first = chats::append(db, me, third, &reply("It sank.")).unwrap();
    let again = chats::add_swipe(db, me, first, "", false).unwrap();
    chats::write_reply(db, me, again, "\n").unwrap();

    chats::finish_interrupted(db).unwrap();
    let cut = chats::path(db, me, chat_id).unwrap();
    assert_eq!(
        (cut.last().unwrap().id, cut.last().unwrap().complete),
        (half, true)
    );
    assert_eq!(texts(&cut)[1..], ["Why tonight?", "The cause"]);
    // It says it broke off, as a reply whose connection broke says so as it ends.
    assert_eq!(
        chats::view(db, me, half).unwrap().ending,
        chats::Ending::BrokeOff
    );
    // Edited, the text is the user's own: it no longer says how the model's reply ended.
    chats::set_content(db, me, half, "The cause was the storm.").unwrap();
    assert_eq!(
        chats::view(db, me, half).unwrap().ending,
        chats::Ending::Whole
    );
    let emptied = chats::path(db, me, other).unwrap();
    assert_eq!((emptied.len(), emptied.last().unwrap().id), (2, asked));
    assert_eq!(
        chats::path(db, me, third).unwrap().last().unwrap().id,
        first
    );
    assert_eq!(chats::swipes(db, me, first).unwrap().len(), 1);
    assert_eq!(
        common::edit::count(&scratch.db, "messages where complete = 0"),
        0
    );
}

/// A reply whose first round went without the tools' definitions and note
/// keeps the estimate of what went, and the provider's count held to it
/// gives the chat's next prompts the true ratio: the finding 1 of 180's review
/// (estimate 1000 of which tools 200, counted 800: ratio 1.0, not 0.8).
#[test]
fn a_count_of_a_prompt_sent_without_its_tools_keeps_the_true_ratio() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    let asked = chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let chat = chats::get(db, me, chat_id).unwrap().unwrap();
    let inputs = chats::prompt_inputs_after(db, me, &chat, None, Some(asked)).unwrap();
    let answered = |tools: usize, first: chats::FirstRound| {
        let id = chats::append(db, me, chat_id, &reply("The causeway.")).unwrap();
        let sent = chats::Sent {
            card: 400,
            history: 600,
            ..chats::Sent::default()
        };
        let context = chats::ContextUse {
            used: 1000,
            size: 8192,
        };
        let fitted = chats::Fitted {
            context,
            sent,
            tools,
            ..common::fitted()
        };
        chats::save_used(db, me, id, &inputs, &[], fitted).unwrap();
        chats::set_model(db, me, id, "m", "p").unwrap();
        let kept = chats::save_reported(db, me, id, fitted, first).unwrap();
        let window = chats::window(db, me, chat_id, 8192, "m", "p").unwrap();
        (kept, window.ratio, chats::view(db, me, id).unwrap())
    };
    let without = |reported| chats::FirstRound {
        without_tools: true,
        reported: Some(reported),
    };
    let (kept, ratio, view) = answered(200, without(800));
    assert_eq!((kept, ratio), (true, Some(1.0)));
    // Kept without the tools, which were the card's: the count equals the
    // estimate, so the view shows the parts unscaled.
    let shown = view.sent.unwrap();
    assert_eq!((shown.card, shown.history), (200, 600));
    assert_eq!(view.context.unwrap().used, 800);
    // A count far below the whole estimate but plausible against what went is kept.
    let (kept, ratio, _) = answered(700, without(250));
    assert!(kept);
    assert!((ratio.unwrap() - 250.0 / 300.0).abs() < 1e-9, "{ratio:?}");
}

/// A count taken by one model never stands for another that continues the
/// reply; one continued by the same model keeps it.
#[test]
fn a_reply_continued_by_another_model_drops_the_first_ones_count() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    let asked = chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let chat = chats::get(db, me, chat_id).unwrap().unwrap();
    let inputs = chats::prompt_inputs_after(db, me, &chat, None, Some(asked)).unwrap();
    let id = chats::append(db, me, chat_id, &reply("The causeway.")).unwrap();
    let fitted = || {
        let context = chats::ContextUse {
            used: 1000,
            size: 8192,
        };
        chats::Fitted {
            context,
            ratio: Some(0.9),
            ..common::fitted()
        }
    };
    chats::save_used(db, me, id, &inputs, &[], fitted()).unwrap();
    chats::set_model(db, me, id, "a", "p").unwrap();
    let first = chats::FirstRound {
        reported: Some(800),
        ..chats::FirstRound::default()
    };
    chats::save_reported(db, me, id, fitted(), first).unwrap();
    let ratio = |model| {
        let window = chats::window(db, me, chat_id, 8192, model, "p").unwrap();
        window.ratio
    };
    chats::set_model(db, me, id, "a", "p").unwrap();
    assert_eq!(ratio("a"), Some(0.8));
    chats::set_model(db, me, id, "b", "p").unwrap();
    assert_eq!(ratio("b"), None);
    // The view shows the estimate, without the first model's count and ratio.
    let shown = chats::view(db, me, id).unwrap().context.unwrap();
    assert_eq!(shown.used, 1000);
}

/// A whole reply being continued when the app closed, before a word came, is
/// as it was; with words it broke off.
#[test]
fn a_continue_cut_off_before_a_word_leaves_the_reply_as_it_was() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let chat_id = chat_with_mira(&scratch, None, 0);
    chats::append(db, me, chat_id, &user("Why tonight?")).unwrap();
    let id = chats::append(db, me, chat_id, &reply("The sea é.")).unwrap();
    chats::reopen(db, me, chat_id).unwrap();
    chats::finish_interrupted(db).unwrap();
    let view = chats::view(db, me, id).unwrap();
    assert_eq!(
        (view.ending, view.message.complete),
        (chats::Ending::Whole, true)
    );
    assert!(!chats::seen(db, me, chat_id).unwrap());

    chats::reopen(db, me, chat_id).unwrap();
    chats::write_reply(db, me, id, " It").unwrap();
    chats::finish_interrupted(db).unwrap();
    let view = chats::view(db, me, id).unwrap();
    assert_eq!(view.ending, chats::Ending::BrokeOff);
    assert!(chats::seen(db, me, chat_id).unwrap());

    // Broken off before, a continue without a word keeps the line.
    chats::reopen(db, me, chat_id).unwrap();
    chats::finish_interrupted(db).unwrap();
    let view = chats::view(db, me, id).unwrap();
    assert_eq!(view.ending, chats::Ending::BrokeOff);
    assert!(!chats::seen(db, me, chat_id).unwrap());
}
