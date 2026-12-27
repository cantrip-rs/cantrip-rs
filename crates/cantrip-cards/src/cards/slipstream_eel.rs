use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    attack_rules: &[lands::attack_rule_defender_controls::<{ lands::sub(Subtype::Island) }>],
    abilities: &[triggers::cycling(mana("{1}{U}"), "Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)")],
    ..oracle::SLIPSTREAM_EEL
};
