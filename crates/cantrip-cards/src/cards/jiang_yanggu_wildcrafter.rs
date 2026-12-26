use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::grant_delayed_ability,
        "Each creature you control with a +1/+1 counter on it has \"{T}: Add one mana of any color.\"",
    )],
    abilities: &[ability(loyalty(-1), effects::plus_one_counter_on_target, "\u{2212}1: Put a +1/+1 counter on target creature.").targets(&[targets::CREATURE])],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::JIANG_YANGGU_WILDCRAFTER
};
