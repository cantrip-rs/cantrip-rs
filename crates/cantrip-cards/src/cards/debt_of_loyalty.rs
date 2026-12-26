use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Regenerate target creature" (CR 701.19a): the next time it would be destroyed this turn.
fn would_be_destroyed(q: &dyn Query, _: &Asker, affected: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.destruction() && z.object == affected && z.to == Zone::graveyard(q.obj(affected).owner))
}

/// Instead its damage is removed, it is tapped, and it leaves combat (CR 701.19a), as the zone change's `regenerated` says.
fn regenerate(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.regenerated = true;
    }
}

/// "You gain control of that creature if it regenerates this way." (CR 611.2a, 701.19c): when this shield is the one used, not when it
/// is created, nor when another saves the creature. The control has no duration.
fn gain_control_of_it(g: &mut dyn Game, asker: &Asker, affected: ObjectId, _: &[Replaced]) -> Vec<Together> {
    g.gain_control(asker.source, affected, asker.controller, Duration::Indefinite);
    Vec::new()
}

fn shield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = EffectKind::Replacement { card: item.ability.card, index: 0, to: Target::None, into: Target::None, value: 0 };
    g.add_effect(item.object, creature, kind, Duration::EndOfTurn);
    Ok(())
}

const TEXT: &str = "Regenerate target creature. You gain control of that creature if it regenerates this way.";

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shield),
    granted_replacements: &[granted_replacement(ReplacementKind::ZoneChange, would_be_destroyed, regenerate, TEXT)
        .once()
        .then(gain_control_of_it)
        .text(TEXT)],
    ..oracle::DEBT_OF_LOYALTY
};
