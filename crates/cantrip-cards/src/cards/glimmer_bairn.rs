use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a token: This creature gets +2/+2 until end of turn." The sacrificed token is one you control (CR 701.21a, 111.1):
/// a permanent you control, so an opponent's token is not a legal choice.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::token_you_control),
        effects::this_gets::<2, 2>,
        "Sacrifice a token: This creature gets +2/+2 until end of turn.",
    )],
    ..oracle::GLIMMER_BAIRN
};
