use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy this spell?", "You may choose new targets for the copy", "Copy it", "Don't copy").no_default();

/// "The opponent to your left" (CR 101.4, 102.2): the first opponent after `you` in turn order; in a two-player game the other
/// player (the rulings).
fn opponent_to_your_left(q: &dyn Query, you: PlayerId) -> Option<PlayerId> {
    q.state().turn_order_from(you).find(|&p| q.state().opponents(you).any(|o| o == p))
}

fn creature_the_opponent_to_your_left_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if opponent_to_your_left(q, asker.controller) == Some(q.controller(id)))
}

/// The two creatures fight if both are still legal targets (CR 701.14b); then, even if one was not, that player may copy the spell
/// and controls the copy (CR 707.10), whose own "opponent to your left" is the one to their left.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::first_target_fights_second(g, item)?;
    let Some(player) = opponent_to_your_left(&*g, item.controller) else { return Ok(()) };
    if effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))? {
        g.copy_spell(item.object, player, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, target(creature_the_opponent_to_your_left_controls)], effect),
    ..oracle::BARROOM_BRAWL
};
