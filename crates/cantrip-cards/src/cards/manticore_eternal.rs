use cantrip_api::*;
use cantrip_mechanics::afflict;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[afflict::trigger::<3>("Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)")],
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    ..oracle::MANTICORE_ETERNAL
};
