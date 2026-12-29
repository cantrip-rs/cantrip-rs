use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// Skyclave Basilica, the back face (CR 712.9): "This land enters tapped. {T}: Add {W}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::SKYCLAVE_BASILICA
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<2>, "When this creature enters, you gain 2 life.")],
    back: Some(&BACK),
    ..oracle::SKYCLAVE_CLERIC
};
