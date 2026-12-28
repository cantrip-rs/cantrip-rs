use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, history::done_this_turn, top_of_library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new("PriorityBoardingReveal", "reveal the top card of your library?", "If its mana value is less than the result, you may exile it and play it this turn  ·  only once each turn", "Reveal it", "Don't");
const EXILE: Question = Question::new("PriorityBoardingExile", "exile the revealed card?", "You may play it this turn", "Exile it", "Leave it");

/// "Whenever you roll a die" (CR 706.2), the result with it. Not at all once its controller has revealed a card with it this turn
/// (CR 603.2h).
fn you_roll_a_die_and_have_not_revealed(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_roll_a_die_with_its_result(q, me, event).filter(|_| !done_this_turn(q, me))
}

/// "You may reveal the top card of your library. Do this only once each turn. Whenever you reveal a card with mana value less than the
/// result this way, ..." (CR 701.20a, 603.2h, 603.12): a yes uses the turn up, whatever the card is, and the second ability is
/// about the card revealed.
fn may_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    if g.history().done_by(item) || !ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    g.note_done(item);
    g.reveal(you, &[top]);
    if i64::from(g.mana_value(top)) < i64::from(item.data[0] as i32) {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_about(item.object, you, AbilityRef::delayed(this, 0), &[top]);
    }
    Ok(())
}

/// "You may exile it. If you do, you may play it this turn." (CR 400.7, 305.1): the card revealed, while it is still in the library.
fn may_exile_and_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&card) = g.event_objects(item).first() else { return Ok(()) };
    if !is_live(g, card) || !g.obj(card).zone.is(ZoneKind::Library) || !ask_may(g, you, item.object, Purpose::Ask(&EXILE))? {
        return Ok(());
    }
    let exiled = g.exile(card);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        g.allow_play(exiled, you, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, you_roll_a_die_and_have_not_revealed),
        may_reveal,
        "Whenever you roll a die, you may reveal the top card of your library. Do this only once each turn. Whenever you reveal a card with mana value less than the result this way, you may exile it. If you do, you may play it this turn.",
    )],
    delayed: &[delayed_trigger(
        may_exile_and_play,
        "Whenever you reveal a card with mana value less than the result this way, you may exile it. If you do, you may play it this turn.",
    )],
    ..oracle::PRIORITY_BOARDING
};
