use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::triggers::ANOTHER_CREATURE_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step."
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    abilities: &[triggered(ANOTHER_CREATURE_DIES, effects::untap_self, "Whenever another creature dies, untap this creature.")],
    ..oracle::GALVANIC_JUGGERNAUT
};
