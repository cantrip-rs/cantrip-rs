use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

/// "{B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery." (CR 701.9a, 118.3): the sacrificed creature
/// may be the Bone-Reader itself; the target may be either player.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, filters::creature)),
        effects::target_player_discards::<1>,
        "{B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::NEZUMI_BONE_READER
};
