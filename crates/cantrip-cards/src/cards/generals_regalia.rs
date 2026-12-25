use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), redirection::chosen_sources_damage_to_you_is_dealt_to_first_target,
        "{3}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature you control instead.")
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    granted_replacements: &[redirection::next_time(replacements::damage_from_chosen_source,
        "The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature you control instead.")],
    ..oracle::GENERALS_REGALIA
};
