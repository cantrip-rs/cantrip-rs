use cantrip_api::*;
use cantrip_mechanics::{copy, effects, sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Flip a coin. If it comes up heads, counter target instant or sorcery spell. If it comes up tails, copy that spell and you may
/// choose new targets for the copy." The flip has no winner or loser (CR 705.2, the ruling).
fn odds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin_for_heads(item.controller) {
        effects::counter_first_target(g, item)
    } else {
        copy::copy_target_spell(g, item)
    }
}

pub static ODDS: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], odds), ..oracle::ODDS };

/// "Target player sacrifices two attacking creatures of their choice": both if they control only two, the one if only one.
fn ends(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let attacking: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.is_attacking(id)).collect();
    sacrifice_one_of(g, player, item.object, 2, attacking)?;
    Ok(())
}

pub static ENDS: CardDef = CardDef { spell: spell(&[targets::PLAYER], ends), ..oracle::ENDS };

pub static CARD: CardDef = CardDef { split: Some((&ODDS, &ENDS)), ..oracle::ODDS_ENDS };

pub static EXTRA: &[&CardDef] = &[&ODDS, &ENDS];
