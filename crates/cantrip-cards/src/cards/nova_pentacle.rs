use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}").and(TAP), redirection::chosen_sources_damage_to_you_is_dealt_to_first_target,
        "{3}, {T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature of an opponent's choice instead.")
        .targets(&[targets::CREATURE.labelled("Creature to be dealt instead the next damage to the activating player from a source they choose").of_an_opponents_choice()])],
    granted_replacements: &[redirection::next_time(replacements::damage_from_chosen_source,
        "The next time a source of your choice would deal damage to you this turn, that damage is dealt to target creature of an opponent's choice instead.")],
    ..oracle::NOVA_PENTACLE
};
