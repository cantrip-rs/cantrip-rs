use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// "That creature deals that damage to itself" (CR 614.9): the attacker is both the source and the new recipient.
fn turn_its_next_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = targets::object(g, item, 0) else { return Ok(()) };
    redirection::this_turn(g, item, 0, attacker, Target::Object(item.object), Target::Object(attacker));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{W}"), turn_its_next_hit,
        "{2}{W}: The next time target attacking creature would deal combat damage to this creature this turn, that creature deals that damage to itself instead.")
        .targets(&[targets::ATTACKING_CREATURE])],
    granted_replacements: &[redirection::next_time(redirection::combat_damage_by_the_creature,
        "The next time target attacking creature would deal combat damage to this creature this turn, that creature deals that damage to itself instead.")],
    ..oracle::SHIELD_DANCER
};
