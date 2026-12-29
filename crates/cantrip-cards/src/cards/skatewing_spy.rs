use cantrip_api::*;
use cantrip_mechanics::{adapt, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &["Flying"],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_flying,
        "Each creature you control with a +1/+1 counter on it has flying.",
    )],
    abilities: &[ability(cost("{5}{U}"), adapt::adapt_this::<2>, "{5}{U}: Adapt 2.")],
    ..oracle::SKATEWING_SPY
};
