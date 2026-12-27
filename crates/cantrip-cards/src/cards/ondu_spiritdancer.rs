use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

fn enchantment_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if history::done_this_turn(q, me) {
        return None;
    }
    triggers::enchantment_you_control_enters(q, me, event)
}

fn may_copy_the_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(enchantment) = item.subject else { return Ok(()) };
    if g.history().done_by(item) || !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    g.note_done(item);
    g.create_token_copies(enchantment, item.controller, 1)?;
    Ok(())
}

/// "Do this only once each turn" (CR 603.2h): the ability triggers until its controller has chosen to make a token this turn, and those
/// already waiting then do nothing. The copy is of the enchantment as it last was if it has left (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, enchantment_you_control_enters),
        may_copy_the_enchantment,
        "Whenever an enchantment you control enters, you may create a token that's a copy of it. Do this only once each turn.",
    )],
    ..oracle::ONDU_SPIRITDANCER
};
