use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// "This land enters tapped." "When this land enters, you gain 2 life." "{T}: Add {W}."
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<2>, "When this land enters, you gain 2 life."),
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
    ],
    ..oracle::KABIRA_CROSSROADS
};
