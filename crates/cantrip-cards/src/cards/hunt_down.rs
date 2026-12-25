use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target creature blocks target creature this turn if able." (CR 509.1c, 611.2a): the first target must block the second if
/// it can, until the turn ends. Each target is checked as Hunt Down resolves (CR 608.2b), so there is nothing to do if either
/// is gone; and the blocker blocks only as far as the rules let it (ruling 2007: if it can't block the other, nothing happens).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(blocker), Some(attacker)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    g.add_effect(item.object, blocker, EffectKind::MustBlockAttacker(attacker), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE, targets::CREATURE], effect), ..oracle::HUNT_DOWN };
