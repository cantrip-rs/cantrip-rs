use cantrip_api::*;
use cantrip_mechanics::{damage_target, discard_chosen, targets};
use cantrip_oracle as oracle;

/// "Carnival deals 1 damage to target creature or planeswalker and 1 damage to that permanent's controller." Both damages are
/// dealt together as one event (CR 120.3, 608.2c). The controller is the one the permanent has as the spell resolves.
fn carnival(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(permanent) = g.state().target(item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    g.damage_together(&[(item.object, Target::Object(permanent), 1), (item.object, Target::Player(controller), 1)]);
    Ok(())
}

/// "Carnage deals 3 damage to target opponent. That player discards two cards." (CR 120.3, 701.9): the player chooses what they
/// discard, whether or not the damage was dealt.
fn carnage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 3);
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    discard_chosen(g, player, item.object, 2)?;
    Ok(())
}

pub static CARNIVAL: CardDef = CardDef { spell: spell(&[targets::CREATURE_OR_PLANESWALKER], carnival), ..oracle::CARNIVAL };

pub static CARNAGE: CardDef = CardDef { spell: spell(&[targets::OPPONENT], carnage), ..oracle::CARNAGE };

pub static CARD: CardDef = CardDef { split: Some((&CARNIVAL, &CARNAGE)), ..oracle::CARNIVAL_CARNAGE };

pub static EXTRA: &[&CardDef] = &[&CARNIVAL, &CARNAGE];
