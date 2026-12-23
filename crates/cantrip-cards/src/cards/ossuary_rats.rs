use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{creature_cards_in_graveyard, damage_target, targets};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals X damage to target creature or planeswalker an opponent controls, where X is the number of
/// creature cards in your graveyard." X is counted as the ability resolves; the one target is dealt nothing if it is gone.
fn damage_equal_to_creature_cards_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creature_cards_in_graveyard(g, item.controller) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        damage_equal_to_creature_cards_in_graveyard,
        "When this creature enters, it deals X damage to target creature or planeswalker an opponent controls, where X is the number of creature cards in your graveyard.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS])],
    ..oracle::OSSUARY_RATS
};
