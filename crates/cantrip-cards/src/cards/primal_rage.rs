use cantrip_api::*;
use cantrip_mechanics::statics::have_trample;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_creatures, have_trample, "Creatures you control have trample. (A creature with trample can deal excess combat damage to the player or planeswalker it's attacking.)"),
    ],
    ..oracle::PRIMAL_RAGE
};
