use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Prevent the next 4 damage ... to target creature you control. Tap that creature. It doesn't untap during your next untap
/// step." (CR 615.7, 701.26a, 502.3): the shield is on the creature, not on this Alchemist, and the creature is tapped as
/// the ability resolves. "Your" untap step is that of the ability's controller, whoever controls the creature then.
fn shield_and_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    prevention::next_damage_to_target(g, item, 0, 0, 4);
    g.end_sentence();
    g.tap(creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringNextUntapStepOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}{W}").and(TAP),
        shield_and_tap,
        "{W}{W}, {T}: Prevent the next 4 damage that would be dealt this turn to target creature you control. Tap that creature. It doesn't untap during your next untap step.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent the next 4 damage that would be dealt this turn to target creature you control.")],
    ..oracle::SAMITE_ALCHEMIST
};
