use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: Target player discards two cards. Activate only as a sorcery." (CR 701.9a, 118.3, 602.5d): the sacrificed
/// creature may be the Hypnotist itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, filters::creature),
        effects::target_player_discards::<2>,
        "Sacrifice a creature: Target player discards two cards. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::SADISTIC_HYPNOTIST
};
