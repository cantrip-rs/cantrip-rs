use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        ability(cost("{4}{W}"), plus_one_counter_on_this, "{4}{W}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::UNHOLY_OFFICIANT
};
