use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice a creature: Destroy target nonblack creature." (CR 602.2, 701.8, 105.2): the tap and the sacrifice of any creature,
/// this one included, are paid as the ability is activated; the target is a creature that is not black.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::creature)),
        effects::destroy_first_target,
        "{T}, Sacrifice a creature: Destroy target nonblack creature.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::STRONGHOLD_ASSASSIN
};
