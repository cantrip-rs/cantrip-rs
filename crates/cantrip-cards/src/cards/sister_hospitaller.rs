use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. You gain life equal to its mana value." (CR 608.2c,
/// 608.2h): the mana value is the card's as it last existed in the graveyard (the ruling), read before it moves, and the life
/// is gained though the card can't return; a target gone by resolution means neither (CR 608.2b).
fn return_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let value = g.mana_value(card);
    g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    g.gain_life(item.controller, value as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, return_and_gain_life, "Medicus Ministorum \u{2014} When this creature enters, return target creature card from your graveyard to the battlefield. You gain life equal to its mana value.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::SISTER_HOSPITALLER
};
