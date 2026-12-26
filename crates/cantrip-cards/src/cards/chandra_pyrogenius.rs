use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "−10: Chandra deals 6 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls."
/// One damage event (CR 120.2).
fn six_to_target_and_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_each_creature_its_player_controls(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::damage_each_opponent_n::<2>, "+2: Chandra deals 2 damage to each opponent."),
        ability(loyalty(-3), effects::damage_first_target::<4>, "\u{2212}3: Chandra deals 4 damage to target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-10),
            six_to_target_and_creatures,
            "\u{2212}10: Chandra deals 6 damage to target player or planeswalker and each creature that player or that planeswalker's controller controls.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::CHANDRA_PYROGENIUS
};
