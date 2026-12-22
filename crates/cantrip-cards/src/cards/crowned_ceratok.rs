use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    statics: &[
        static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample.",
    ),
    ],
    ..oracle::CROWNED_CERATOK
};
