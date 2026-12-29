use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Discard an artifact card: This creature gets +2/+2 until end of turn." (CR 602.2, 701.9a, 611.2a): the discard of an
/// artifact card is the cost, and the creature itself is the only object the pump affects.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, targets::filters::artifact),
        effects::this_gets::<2, 2>,
        "Discard an artifact card: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::FLESHGRAFTER
};
