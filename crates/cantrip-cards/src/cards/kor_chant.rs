use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN],
        redirection::chosen_sources_damage_to_first_target_is_dealt_to_second,
    ),
    granted_replacements: &[redirection::all_damage(replacements::damage_from_chosen_source,
        "All damage that would be dealt this turn to target creature you control by a source of your choice is dealt to another target creature instead.")],
    ..oracle::KOR_CHANT
};
