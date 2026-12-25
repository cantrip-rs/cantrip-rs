use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, return target artifact card from your graveyard to your hand. You gain life equal to that card's
/// mana value." The card is returned only if it is still a legal target as the ability resolves (CR 608.2b), and its mana value is
/// read as it last existed in the graveyard, before it moves (CR 608.2h). When the card is not moved, nothing is gained at all.
/// An artifact of mana value zero (Memnite) is moved and gains no life.
fn return_then_gain_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let life = g.mana_value(card);
    g.return_to_hand(&[card]);
    g.gain_life(item.controller, life as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, return_then_gain_its_mana_value, "When this creature enters, return target artifact card from your graveyard to your hand. You gain life equal to that card's mana value.")
        .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::RAZOR_HIPPOGRIFF
};
