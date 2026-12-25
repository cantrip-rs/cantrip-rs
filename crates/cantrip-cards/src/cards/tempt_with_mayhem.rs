use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Choose target instant or sorcery spell. Each opponent may copy that spell and may choose new targets for the copy they
/// control. You copy that spell once plus an additional time for each opponent who copied the spell this way. You may choose new
/// targets for the copies you control." Each opponent in turn order, the active player first if they are one, decides whether to
/// copy the spell and chooses the copy's targets, and that copy is put onto the stack before the next opponent decides (ruling
/// 2024-06-07, so not `tempting_offer::accepting_opponents`). Each copy is controlled by the player who made it (CR 707.10c); the
/// controller's copies are made last, so they resolve first. With the target gone the spell does not resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let copied = copy::each_may_copy_the_spell(g, item.object, spell, |g, p| g.state().opponents(you).any(|o| o == p))?;
    for _ in 0..=copied {
        g.copy_spell(spell, you, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], effect), ..oracle::TEMPT_WITH_MAYHEM };
