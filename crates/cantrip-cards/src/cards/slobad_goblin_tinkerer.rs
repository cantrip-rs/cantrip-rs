use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice an artifact: Target artifact gains indestructible until end of turn." (CR 702.12b, 611.2a). The target is chosen
/// before the cost is paid (CR 602.2b, 601.2c, 601.2h), so the artifact sacrificed may be the target, and then the ability does nothing
/// (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::artifact),
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Sacrifice an artifact: Target artifact gains indestructible until end of turn.",
    )
    .targets(&[targets::ARTIFACT])],
    ..oracle::SLOBAD_GOBLIN_TINKERER
};
