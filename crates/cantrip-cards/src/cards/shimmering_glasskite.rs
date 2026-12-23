use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::first_targeting_each_turn).for_the_first_time(),
        triggers::counter_that_spell_or_ability,
        "Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.",
    )],
    ..oracle::SHIMMERING_GLASSKITE
};
