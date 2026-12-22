use cantrip_api::*;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    ..oracle::ASHEN_MONSTROSITY
};
