use cantrip_api::*;
use cantrip_mechanics::{statics::{grant_delayed_ability, your_creatures}, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::first_targeting_each_turn).for_the_first_time(),
        triggers::counter_that_spell_or_ability,
        "Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        grant_delayed_ability,
        "Creatures you control have \"Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.\"",
    )],
    ..oracle::KIRA_GREAT_GLASS_SPINNER
};
