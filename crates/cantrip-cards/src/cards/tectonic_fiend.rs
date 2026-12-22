use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{4}{R}{R}"), "Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
    ],
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    ..oracle::TECTONIC_FIEND
};
