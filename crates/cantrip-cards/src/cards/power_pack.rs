use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from your graveyard chosen at random. At the beginning of your next upkeep, you may cast that
/// card" (CR 701.13a, 603.7): the delayed ability is about the card exiled, and is made only if one was.
fn exile_and_cast_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(&exiled) = g.exile_all(&[card]).first() {
        g.end_sentence();
        let you = item.controller;
        g.delayed_trigger(
            DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(you) },
            item.object,
            you,
            AbilityRef::delayed(item.ability.card, 0),
            Target::Object(exiled),
        );
    }
    Ok(())
}

/// "You may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead" (CR 608.2g,
/// 118.9, 614.1a), if it is still the card exiled (CR 603.7c, 400.7).
fn may_cast_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in library::still_exiled(g, item.subject.object().as_slice()) {
        effects::may_cast_card(g, item, card, Some(ManaCost::ZERO), false, ExileInstead::Spell)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        exile_and_cast_next_upkeep,
        "Whenever Power Pack deals combat damage to a player, exile target instant or sorcery card from your graveyard chosen at random. At the beginning of your next upkeep, you may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead.",
    )
    .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.chosen_at_random()])],
    delayed: &[delayed_trigger(
        may_cast_that_card,
        "At the beginning of your next upkeep, you may cast that card without paying its mana cost. If that spell would be put into your graveyard, exile it instead.",
    )],
    ..oracle::POWER_PACK
};
