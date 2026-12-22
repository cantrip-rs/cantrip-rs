use cantrip_api::*;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    abilities: &[
        triggers::cycling(mana("{B/R}"), "Cycling {B/R} ({B/R}, Discard this card: Draw a card.)"),
    ],
    ..oracle::MONSTROUS_CARABID
};
