use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Choose up to two target creature cards in your graveyard. An opponent chooses one of them. Return that card to your hand. Return
/// the other to the battlefield under your control. It gains haste. Exile it at the beginning of the next end step." (CR 608.2b-d,
/// 611.2a, 603.7): of two cards still legal, an opponent of your choice picks the one for your hand; a single one is that card,
/// with nothing for the battlefield (the ruling). The haste has no duration.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = targets::legal_objects(g, item);
    let Some(to_hand) = choose::opponent_chooses_one(g, you, item.object, Purpose::ReturnToHand, cards.clone())? else { return Ok(()) };
    g.return_to_hand(&[to_hand]);
    let Some(other) = cards.into_iter().find(|&card| card != to_hand) else { return Ok(()) };
    let creature = g.put_onto_battlefield(other, you, false)?;
    if g.is_on_battlefield(creature) {
        effects::gain_haste(g, item.object, creature);
        delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)], effect),
    ways: &[flashback::way(cost("{4}{B}{R}"), "Flashback {4}{B}{R}")],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::WAKE_TO_SLAUGHTER
};
