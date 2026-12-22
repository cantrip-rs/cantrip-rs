use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{4}"), effects::plus_one_counter_on_this, "{4}: Put a +1/+1 counter on Ant-Man."),
    ],
    ..oracle::ANT_MAN_SCOTT_LANG
};
