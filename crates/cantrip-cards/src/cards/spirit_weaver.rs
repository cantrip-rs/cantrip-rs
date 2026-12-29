use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}: Target green or blue creature gets +0/+1 until end of turn." The target is a creature that is green or blue (CR 115.1,
/// 105.2): as the target is chosen and as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}"), effects::target_creature_gets::<0, 1>, "{2}: Target green or blue creature gets +0/+1 until end of turn.")
        .targets(&[targets::creature_of_either_color::<{ Color::Green as u8 }, { Color::Blue as u8 }>()])],
    ..oracle::SPIRIT_WEAVER
};
