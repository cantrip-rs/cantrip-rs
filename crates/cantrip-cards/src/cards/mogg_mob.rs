use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: It deals 3 damage divided as you choose among one, two, or three targets" (CR 601.2d, 602.2b,
/// 608.2h): targets and shares are fixed as it is activated, and an illegal target's share is lost (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::damage_divided_among_targets,
        "Sacrifice this creature: It deals 3 damage divided as you choose among one, two, or three targets.",
    )
    .targets(&[targets::ANY.between(1, 3)])
    .divide(Divide { total: 3, reads: None })],
    ..oracle::MOGG_MOB
};
