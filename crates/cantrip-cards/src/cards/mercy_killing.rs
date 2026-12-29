use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature's controller sacrifices it, then creates X 1/1 green and white Elf Warrior creature tokens, where X is
/// that creature's power." (CR 701.21a, 608.2c, 608.2h): the player who controls it as this resolves does both; X is the power
/// it last had on the battlefield, or has now where it could not be sacrificed; a negative power makes none (CR 107.1b). The
/// tokens come even when an effect keeps the creature from being sacrificed (CR 101.3).
fn mercy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let player = g.controller(creature);
    g.sacrifice(player, &[creature]);
    g.end_sentence();
    let x = targets::power_or_last_known(g, creature).max(0) as u32;
    tokens::create(g, player, &tokens::ELF_WARRIOR_GREEN_AND_WHITE, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], mercy), ..oracle::MERCY_KILLING };

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR_GREEN_AND_WHITE];
