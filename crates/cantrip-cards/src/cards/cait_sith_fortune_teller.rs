use cantrip_api::*;
use cantrip_mechanics::{effects, library, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Lucky Slots — At the beginning of combat on your turn, scry 1, then exile the top card of your library. You may play that card this turn."
/// (CR 701.22, 608.2c, 305.1): the scry is done in full first, so what it leaves on top is the card exiled. The exiled card is
/// handed to the reflexive ability (CR 603.12), which triggers only when a card really was exiled this way.
fn scry_then_exile_and_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    let exiled = library::exile_top_play_this_turn(g, item.controller, 1);
    if !exiled.is_empty() {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_about(item.object, item.controller, AbilityRef::delayed(this, 0), &exiled);
    }
    Ok(())
}

/// "When you exile a card this way, target creature you control gets +X/+0 until end of turn, where X is that card's mana value"
/// (CR 603.12, 608.2h, 202.3): the card is the one the first part exiled, its mana value read as this ability resolves, and the
/// target is the creature chosen as the ability went on the stack. A card with no mana value (a land) gives +0/+0.
fn target_creature_gets_plus_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&card) = g.event_objects(item).first() else { return Ok(()) };
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.mana_value(card) as i32;
    pump(g, item.object, creature, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        scry_then_exile_and_play,
        "Lucky Slots — At the beginning of combat on your turn, scry 1, then exile the top card of your library. You may play that card this turn.",
    )],
    delayed: &[delayed_trigger(
        target_creature_gets_plus_mana_value,
        "When you exile a card this way, target creature you control gets +X/+0 until end of turn, where X is that card's mana value.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::CAIT_SITH_FORTUNE_TELLER
};
