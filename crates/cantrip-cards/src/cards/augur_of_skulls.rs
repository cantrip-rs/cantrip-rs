use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets, your_upkeep};
use cantrip_oracle as oracle;

/// "{1}{B}: Regenerate this creature." (CR 701.19): a regeneration shield for the Augur.
/// "Sacrifice this creature: Target player discards two cards. Activate only during your upkeep." (CR 701.9a, 118.3, 602.5b): the
/// Augur is sacrificed as the cost, and only the controller's own upkeep allows it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature."),
        ability(
            SACRIFICE_THIS,
            effects::target_player_discards::<2>,
            "Sacrifice this creature: Target player discards two cards. Activate only during your upkeep.",
        )
        .targets(&[targets::PLAYER])
        .condition(your_upkeep),
    ],
    ..oracle::AUGUR_OF_SKULLS
};
