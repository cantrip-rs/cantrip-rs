use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    abilities: &[
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
    ],
    ..oracle::DEATHBELLOW_RAIDER
};
