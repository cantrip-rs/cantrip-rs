use cantrip_api::*;
use cantrip_mechanics::{adapt, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &["Trample"],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample.",
    )],
    abilities: &[ability(cost("{2}{G}"), adapt::adapt_this::<2>, "{2}{G}: Adapt 2.")],
    ..oracle::TROLLBRED_GUARDIAN
};
