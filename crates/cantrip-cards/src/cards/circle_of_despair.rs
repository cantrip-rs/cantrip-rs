use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::creature)),
        prevention::next_time_chosen_source_would_damage_first_target,
        "{1}, Sacrifice a creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage.",
    )
    .targets(&[targets::ANY])],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE
        .text("The next time a source of your choice would deal damage to any target this turn, prevent that damage.")],
    ..oracle::CIRCLE_OF_DESPAIR
};
