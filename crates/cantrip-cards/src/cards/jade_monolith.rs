use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements, targets};
use cantrip_oracle as oracle;

/// The creature is targeted as the ability is activated; the source is chosen as it resolves (CR 609.7a). "That source deals that
/// damage to you instead" (CR 614.1a, 614.9): the same damage by the same source, dealt to the player who activated the ability
/// (CR 109.5).
fn monolith(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::chosen_source_this_turn(g, item, 0, Target::Object(creature), Target::Player(item.controller))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), monolith,
        "{1}: The next time a source of your choice would deal damage to target creature this turn, that source deals that damage to you instead.")
        .targets(&[targets::CREATURE])],
    granted_replacements: &[redirection::next_time(replacements::damage_from_chosen_source,
        "The next time a source of your choice would deal damage to target creature this turn, that source deals that damage to you instead.")],
    ..oracle::JADE_MONOLITH
};
