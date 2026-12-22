use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tempting_offer};
use cantrip_oracle as oracle;

/// "Each opponent may copy that spell and may choose new targets for the copy they control."
const OFFER: Question = Question::new("CopySpell", "copy that spell?", "You may choose new targets for the copy you control", "Copy it", "Don't copy");

/// "Choose target instant or sorcery spell. Each opponent may copy that spell and may choose new targets for the copy they
/// control. You copy that spell once plus an additional time for each opponent who copied the spell this way. You may choose new
/// targets for the copies you control." Each copy is controlled by the player who made it, who chooses its targets as it is
/// made (CR 707.10c); the controller's copies are made last, so they resolve first. With the target gone the spell does not
/// resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let accepted = tempting_offer::accepting_opponents(g, you, |g, opponent| effects::ask_may(g, opponent, item.object, Purpose::Ask(&OFFER)))?;
    for &opponent in &accepted {
        g.copy_spell(spell, opponent, true)?;
    }
    for _ in 0..=accepted.len() {
        g.copy_spell(spell, you, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], effect), ..oracle::TEMPT_WITH_MAYHEM };
