use cantrip_api::*;
use cantrip_mechanics::kicker::enters_with_plus_one_counters_if_kicked;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{8}")),
    enters: Some(enters_with_plus_one_counters_if_kicked::<5>),
    ..oracle::LLANOWAR_ELITE
};
