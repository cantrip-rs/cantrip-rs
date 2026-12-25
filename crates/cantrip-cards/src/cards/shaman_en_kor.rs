use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        redirection::EN_KOR,
        ability(cost("{1}{W}"), redirection::chosen_sources_damage_to_first_target_is_dealt_to_this::<1>,
            "{1}{W}: The next time a source of your choice would deal damage to target creature this turn, that damage is dealt to this creature instead.")
            .targets(&[targets::CREATURE]),
    ],
    granted_replacements: &[
        redirection::EN_KOR_REDIRECTION,
        redirection::next_time(replacements::damage_from_chosen_source,
            "The next time a source of your choice would deal damage to target creature this turn, that damage is dealt to this creature instead."),
    ],
    ..oracle::SHAMAN_EN_KOR
};
