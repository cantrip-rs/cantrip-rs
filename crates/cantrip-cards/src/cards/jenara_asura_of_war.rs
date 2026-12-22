use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{1}{W}"), plus_one_counter_on_this, "{1}{W}: Put a +1/+1 counter on Jenara."),
    ],
    ..oracle::JENARA_ASURA_OF_WAR
};
