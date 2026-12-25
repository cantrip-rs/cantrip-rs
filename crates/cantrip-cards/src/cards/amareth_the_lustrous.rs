use cantrip_api::*;
use cantrip_mechanics::{effects, select, top_of_library};
use cantrip_oracle as oracle;

const REVEAL_TOP: Question = Question::new(
    "Reveal", "reveal the top card of your library and put it into your hand?", "If you don't, it stays on top", "Reveal it", "Don't reveal",
);

/// "Whenever another permanent you control enters" (CR 603.6a): a permanent under the source's controller's control as it entered,
/// other than the source itself. The entering permanent is the event's subject, so the trigger is about it (CR 603.2c). Written
/// here: Amareth, the Lustrous is the only card that prints this trigger.
fn another_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source && to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "Whenever another permanent you control enters, look at the top card of your library. If it shares a card type with that
/// permanent, you may reveal that card and put it into your hand." (CR 603.2, 205.2a, 701.20, 401.2). The top card is looked at
/// (CR 401.2: the library is not revealed), and it is only offered when it shares a card type with the entering permanent, read
/// as the permanent is now (`select::objects_share_a_card_type`, as Reality Scramble's "shares a card type" reads it). A card
/// that does not share one stays on top, and a yes reveals it and puts it into the hand.
fn look_at_top_take_if_it_shares_a_card_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.look_at(you, &[top]);
    if !select::objects_share_a_card_type(g, &[permanent, top]) {
        return Ok(());
    }
    if effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL_TOP))? {
        g.reveal(you, &[top]);
        g.return_to_hand_revealed(&[top]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_permanent_you_control_enters),
            look_at_top_take_if_it_shares_a_card_type,
            "Whenever another permanent you control enters, look at the top card of your library. If it shares a card type with that permanent, you may reveal that card and put it into your hand.",
        ),
    ],
    ..oracle::AMARETH_THE_LUSTROUS
};
