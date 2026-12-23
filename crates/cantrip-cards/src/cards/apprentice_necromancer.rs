use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// Return target creature card from your graveyard to the battlefield. That creature gains haste. At the beginning of the next end
/// step, sacrifice it (CR 603.7). The sacrificed creature is not a legal target: targets are chosen before costs are paid (CR 601.2c, 601.2g, 602.2).
fn return_with_haste_then_sacrifice_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if g.obj(creature).zone.is(ZoneKind::Battlefield) {
        effects::gain_haste(g, item.object, creature);
        delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(TAP).and(SACRIFICE_THIS),
        return_with_haste_then_sacrifice_at_end_step,
        "{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the battlefield. That creature gains haste. At the beginning of the next end step, sacrifice it.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "At the beginning of the next end step, sacrifice it.")],
    ..oracle::APPRENTICE_NECROMANCER
};
