use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nontoken creature that's attacking that player" (CR 115.1, 508.1b): the player attacked, the ability's subject, and not a
/// planeswalker of theirs.
fn nontoken_creature_attacking_that_player(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONTOKEN_CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id && a.target == q.event_subject()))
}

/// "Create a token that's a copy of that creature, except it's 1/1. The token enters tapped and attacking that player. Sacrifice it at
/// the beginning of the next end step" (CR 707.9b, 508.4, 603.7c). It was never declared as an attacker.
fn copy_attacking_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature).sized(1, 1);
    let tokens = g.create_token_copies_attacking(values, item.controller, 1, true, Some(item.subject))?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_creature_tokens, statics::have_menace, "Creature tokens you control have menace.")],
    abilities: &[triggered(
        triggers::YOU_ATTACK_A_PLAYER,
        copy_attacking_that_player,
        "Whenever you attack a player, choose target nontoken creature that's attacking that player. Create a token that's a copy of that creature, except it's 1/1. The token enters tapped and attacking that player. Sacrifice it at the beginning of the next end step.",
    )
    .targets(&[target(nontoken_creature_attacking_that_player)])],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::ECHOING_ASSAULT
};
