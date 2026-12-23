use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}, Sacrifice a creature: Destroy target nonblack creature." (CR 602.2, 701.8, 105.2): the {B} and the sacrifice are both
/// costs paid as the ability is activated; the target is a nonblack creature and a regeneration shield can save it.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(sacrifice(1, targets::filters::creature)),
        effects::destroy_first_target,
        "{B}, Sacrifice a creature: Destroy target nonblack creature.",
    )
    .targets(&[targets::NONBLACK_CREATURE])],
    ..oracle::ATTRITION
};
