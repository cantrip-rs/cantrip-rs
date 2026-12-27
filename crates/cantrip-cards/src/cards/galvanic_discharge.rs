use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::get_three_energy_then_pay_any_for_damage_to_first_target),
    ..oracle::GALVANIC_DISCHARGE
};
