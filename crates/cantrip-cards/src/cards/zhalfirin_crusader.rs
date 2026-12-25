use cantrip_api::*;
use cantrip_mechanics::{flanking, redirection, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flanking::TRIGGER, ability(cost("{1}{W}"), redirection::next_damage_to_this_is_dealt_to_first_target::<1>,
        "{1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to any target instead.")
        .targets(&[targets::ANY])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to this creature this turn is dealt to any target instead.")],
    ..oracle::ZHALFIRIN_CRUSADER
};
