use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, damage_target, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Undergrowth \u{2014} When this creature enters, it deals 1 damage to target opponent for each creature card in your
/// graveyard." (CR 120.3, 608.2h): the cards are counted as the ability resolves, cards only, so tokens never count and an
/// artifact creature card does; the Giant itself counts if it has died by then. One source deals it all at once.
fn undergrowth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = creature_cards_in_graveyard(g, item.controller);
    damage_target(g, item, 0, cards as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        undergrowth,
        "Undergrowth \u{2014} When this creature enters, it deals 1 damage to target opponent for each creature card in your graveyard.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::LOTLETH_GIANT
};
