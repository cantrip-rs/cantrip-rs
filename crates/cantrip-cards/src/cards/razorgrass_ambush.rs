use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets};
use cantrip_oracle as oracle;

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    abilities: &[mana_ability(TAP, add(Mana::W), "{T}: Add {W}.")],
    ..oracle::RAZORGRASS_FIELD
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::damage_first_target::<3>),
    back: Some(&BACK),
    ..oracle::RAZORGRASS_AMBUSH
};
