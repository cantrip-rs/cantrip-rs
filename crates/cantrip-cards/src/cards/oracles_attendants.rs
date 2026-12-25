use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, redirection::chosen_sources_damage_to_first_target_is_dealt_to_this::<0>,
        "{T}: All damage that would be dealt to target creature this turn by a source of your choice is dealt to this creature instead.")
        .targets(&[targets::CREATURE])],
    granted_replacements: &[redirection::all_damage(replacements::damage_from_chosen_source,
        "All damage that would be dealt to target creature this turn by a source of your choice is dealt to this creature instead.")],
    ..oracle::ORACLES_ATTENDANTS
};
