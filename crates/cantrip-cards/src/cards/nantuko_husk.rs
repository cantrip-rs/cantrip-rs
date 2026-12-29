use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: This creature gets +2/+2 until end of turn." Any creature you control may be sacrificed, this creature
/// included (CR 701.21a); then it is no longer there to get the bonus (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::creature),
        effects::this_gets::<2, 2>,
        "Sacrifice a creature: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::NANTUKO_HUSK
};
