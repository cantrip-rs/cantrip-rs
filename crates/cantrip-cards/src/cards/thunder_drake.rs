use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::flurry;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        flurry::trigger("Whenever you cast your second spell each turn, put a +1/+1 counter on this creature.", effects::plus_one_counter_on_this),
    ],
    ..oracle::THUNDER_DRAKE
};
