use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_hexproof, "Creatures you control have hexproof.")],
    abilities: &[ability(cost("{1}{G}"), regenerate::target_effect, "{1}{G}: Regenerate target creature.").targets(&[targets::CREATURE])],
    ..oracle::ASCETICISM
};
