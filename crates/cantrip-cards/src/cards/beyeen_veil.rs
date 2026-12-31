use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// Beyeen Coast, the back face (CR 712.9): "This land enters tapped. {T}: Add {U}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::BEYEEN_COAST
};

/// "Creatures your opponents control get -2/-0 until end of turn." (CR 611.2c): the creatures there as it resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::creatures_your_opponents_control_get::<-2, 0>),
    back: Some(&BACK),
    ..oracle::BEYEEN_VEIL
};
