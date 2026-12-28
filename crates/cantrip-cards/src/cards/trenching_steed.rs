use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a land: This creature gets +0/+3 until end of turn." Any land you control may be sacrificed (CR 701.21a), tapped or not.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::land),
        effects::this_gets::<0, 3>,
        "Sacrifice a land: This creature gets +0/+3 until end of turn.",
    )],
    ..oracle::TRENCHING_STEED
};
