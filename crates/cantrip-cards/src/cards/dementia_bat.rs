use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{4}{B}, Sacrifice this creature: Target player discards two cards." (CR 701.9a, 118.3): no timing limit, so it may be
/// activated at instant speed; the Bat is the sacrificed creature.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{B}").and(SACRIFICE_THIS),
        effects::target_player_discards::<2>,
        "{4}{B}, Sacrifice this creature: Target player discards two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::DEMENTIA_BAT
};
