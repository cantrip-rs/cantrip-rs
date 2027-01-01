use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN.between(2, 2)], fight::first_target_deals_its_power_to_each_other_target),
    ..oracle::BETRAYAL_AT_THE_VAULT
};
