use cantrip_api::*;
use cantrip_mechanics::{effects, sunburst};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(sunburst::enters),
    abilities: &[ability(cost("{2}").and(SACRIFICE_THIS), effects::destroy_each_nonland_permanent_with_mana_value_of_counters::<{ CounterKind::Charge as usize }>, "{2}, Sacrifice Engineered Explosives: Destroy each nonland permanent with mana value equal to the number of charge counters on Engineered Explosives.")],
    ..oracle::ENGINEERED_EXPLOSIVES
};
