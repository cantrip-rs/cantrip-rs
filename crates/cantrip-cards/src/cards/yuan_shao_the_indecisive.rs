use cantrip_api::*;
use cantrip_mechanics::statics::{have_cant_be_blocked_by_more_than_one_creature, your_creatures};
use cantrip_oracle as oracle;

const EACH_CREATURE_TEXT: &str = "Each creature you control can't be blocked by more than one creature.";

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, your_creatures, have_cant_be_blocked_by_more_than_one_creature, EACH_CREATURE_TEXT)],
    ..oracle::YUAN_SHAO_THE_INDECISIVE
};
