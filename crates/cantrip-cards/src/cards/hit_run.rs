use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Target player sacrifices an artifact or creature of their choice. Hit deals damage to that player equal to that permanent's
/// mana value": the permanent as it last existed on the battlefield (CR 608.2h). Nothing sacrificed, no damage.
fn hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let left = sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Artifact) || c.is(CardType::Creature))?;
    if let Some(&permanent) = left.permanents().first() {
        g.damage(item.object, Target::Player(player), g.mana_value(permanent));
    }
    Ok(())
}

pub static HIT: CardDef = CardDef { spell: spell(&[targets::PLAYER], hit), ..oracle::HIT };

/// "Attacking creatures you control get +1/+0 until end of turn for each other attacking creature": every attacking creature but
/// itself counts, another player's too, and both the creatures and the number are settled as it resolves (CR 611.2c, 608.2h).
fn run(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let attacking = g.state().battlefield().iter().filter(|&&id| g.is_attacking(id)).count() as i32;
    effects::pump_creatures_where(g, item.object, |q, id| q.is_attacking(id) && q.controller(id) == you, attacking - 1, 0);
    Ok(())
}

pub static RUN: CardDef = CardDef { spell: spell(&[], run), ..oracle::RUN };

pub static CARD: CardDef = CardDef { split: Some((&HIT, &RUN)), ..oracle::HIT_RUN };

pub static EXTRA: &[&CardDef] = &[&HIT, &RUN];
