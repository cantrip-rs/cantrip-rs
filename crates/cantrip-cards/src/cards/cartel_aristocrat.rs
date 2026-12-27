use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice another creature: This creature gains protection from the color of your choice until end of turn." The
/// sacrifice is the cost (CR 118.8, 701.21a) and it is of a creature other than this one (CR 109.2); the color is chosen as
/// the ability resolves (CR 608.2d).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::another_creature),
        effects::this_creature_gains_protection_from_chosen_color,
        "Sacrifice another creature: This creature gains protection from the color of your choice until end of turn.",
    )],
    ..oracle::CARTEL_ARISTOCRAT
};
