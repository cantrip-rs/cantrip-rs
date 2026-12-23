use cantrip_api::*;
use cantrip_mechanics::{spore, statics, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[spore::UPKEEP],
    // "Remove two spore counters from this creature: Create a 1/1 green Saproling creature token." The ability the creatures
    // are given: the creature it is on is its source (CR 113.7), so the counters come off that creature.
    delayed: &[ability(
        remove_counters(CounterKind::Spore, 2),
        tokens::create_a_saproling,
        "Remove two spore counters from this creature: Create a 1/1 green Saproling creature token.",
    )],
    // "Creatures you control have ..." (CR 613.1f, layer 6): this creature included, as it is a creature.
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Creatures you control have \"Remove two spore counters from this creature: Create a 1/1 green Saproling creature token.\"",
    )],
    ..oracle::SPOROLOTH_ANCIENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
