use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, this enchantment deals 1 damage to each opponent and you gain 1 life." One damage event for
/// each opponent still in the game (CR 120.2, 102.2), then the controller gains 1 life (CR 119.3).
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_gain_life(g, item, 1)
}

/// "It deals 4 damage to target opponent and you gain 4 life" (CR 120.3, 119.3). The enchantment is sacrificed as the cost, so
/// its damage comes from its last known information (CR 608.2h).
fn four_to_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_target_and_gain_life(g, item, 4, 4)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOUR_UPKEEP,
            drain,
            "At the beginning of your upkeep, this enchantment deals 1 damage to each opponent and you gain 1 life.",
        ),
        ability(
            cost("{5}{B}").and(SACRIFICE_THIS),
            four_to_target_opponent,
            "{5}{B}, Sacrifice this enchantment: It deals 4 damage to target opponent and you gain 4 life.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::ILL_GOTTEN_INHERITANCE
};
