use cantrip_api::*;
use cantrip_mechanics::{effects, players, targets};
use cantrip_oracle as oracle;

/// "Each opponent may copy that spell and may choose new targets for the copy they control."
const OFFER: Question = Question::new("CopySpell", "copy that spell?", "You may choose new targets for the copy you control", "Copy it", "Don't copy");

/// "Choose target instant or sorcery spell. Each opponent may copy that spell and may choose new targets for the copy they
/// control. You copy that spell once plus an additional time for each opponent who copied the spell this way. You may choose new
/// targets for the copies you control." Each opponent in turn order, the active player first if they are one, decides whether to
/// copy the spell and chooses the copy's targets, and that copy is put onto the stack before the next opponent decides (ruling
/// 2024-06-07, so not `tempting_offer::accepting_opponents`). Each copy is controlled by the player who made it (CR 707.10c); the
/// controller's copies are made last, so they resolve first. With the target gone the spell does not resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut accepted = 0;
    players::each_in_turn(g, &opponents, |g, opponent| {
        if effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER))? {
            g.copy_spell(spell, opponent, true)?;
            accepted += 1;
        }
        Ok(())
    })?;
    for _ in 0..=accepted {
        g.copy_spell(spell, you, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], effect), ..oracle::TEMPT_WITH_MAYHEM };
