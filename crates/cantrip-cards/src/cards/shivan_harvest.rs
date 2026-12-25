use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}, Sacrifice a creature: Destroy target nonbasic land." (CR 602.2, 701.8, 305.6): the sacrifice is a cost; the target
/// is any nonbasic land, the controller's own included, and a basic land is not a legal target.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(sacrifice(1, targets::filters::creature)),
        effects::destroy_first_target,
        "{1}{R}, Sacrifice a creature: Destroy target nonbasic land.",
    )
    .targets(&[targets::NONBASIC_LAND])],
    ..oracle::SHIVAN_HARVEST
};
