use cantrip_api::*;
use cantrip_mechanics::{earthbend, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[earthbend::enters::<2>("When this creature enters, earthbend 2.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Creatures you control with +1/+1 counters on them have trample.",
    )],
    delayed: &[earthbend::RETURN],
    ..oracle::BADGERMOLE
};
