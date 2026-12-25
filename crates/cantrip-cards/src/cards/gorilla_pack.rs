use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[state_triggered(lands::you_control_no_land_type::<{ lands::sub(Subtype::Forest) }>, effects::sacrifice_self,
        "When you control no Forests, sacrifice this creature.")],
    attack_rules: &[lands::attack_rule_defender_controls::<{ lands::sub(Subtype::Forest) }>],
    ..oracle::GORILLA_PACK
};
