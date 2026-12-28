use cantrip_api::*;
use cantrip_mechanics::{earthbend, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[earthbend::enters::<2>("When this creature enters, earthbend 2.")],
    statics: &[static_ability(Layer::Ability, statics::your_land_creatures, statics::have_vigilance, "Land creatures you control have vigilance.")],
    delayed: &[earthbend::RETURN],
    ..oracle::EARTHBENDING_STUDENT
};
