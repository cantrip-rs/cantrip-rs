use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice an artifact: Proliferate." (CR 602.2b, 701.34a): the artifact is a cost, sacrificed before the proliferate, so it is
/// not a candidate; the Throne itself may be the artifact sacrificed, and choosing none is legal.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, targets::filters::artifact)),
        effects::proliferate,
        "{T}, Sacrifice an artifact: Proliferate.",
    )],
    ..oracle::THRONE_OF_GETH
};
