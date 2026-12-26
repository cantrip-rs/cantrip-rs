use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−8: Chandra Nalaar deals 10 damage to target player or planeswalker and each creature that player or that planeswalker's controller
/// controls." One damage event (CR 120.2).
fn ten_to_target_and_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_each_creature_its_player_controls(g, item, 10);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::damage_first_target::<1>, "+1: Chandra Nalaar deals 1 damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
        ability(loyalty_minus_x(), effects::damage_first_target_x, "\u{2212}X: Chandra Nalaar deals X damage to target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            ten_to_target_and_creatures,
            "\u{2212}8: Chandra Nalaar deals 10 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::CHANDRA_NALAAR
};
