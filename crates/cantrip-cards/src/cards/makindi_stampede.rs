use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// Makindi Mesas, the back face: a land that enters tapped (CR 614.1d) and taps for {W}.
pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::MAKINDI_MESAS
};

/// "Creatures you control get +2/+2 until end of turn." (CR 611.2c): those on the battlefield as it resolves, and no others.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_get::<2, 2>),
    back: Some(&BACK),
    ..oracle::MAKINDI_STAMPEDE
};
