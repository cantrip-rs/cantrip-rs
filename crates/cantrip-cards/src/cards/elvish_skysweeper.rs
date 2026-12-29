use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{4}{G}, Sacrifice a creature: Destroy target creature with flying." (CR 602.2, 701.21a): the sacrifice is any creature you control,
/// this one included. The target is chosen before the sacrifice is paid (CR 601.2c, 601.2h, 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{G}").and(sacrifice(1, targets::filters::creature)),
        effects::destroy_first_target,
        "{4}{G}, Sacrifice a creature: Destroy target creature with flying.",
    )
    .targets(&[targets::CREATURE_WITH_FLYING])],
    ..oracle::ELVISH_SKYSWEEPER
};
