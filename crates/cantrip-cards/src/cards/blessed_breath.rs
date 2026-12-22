use cantrip_api::*;
use cantrip_mechanics::{choose_color, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn" (CR 702.16a, 611.2a): the
/// color is chosen as the text is carried out (CR 608.2d), and not at all with the creature no longer a legal target (CR 608.2b).
fn gains_protection_from_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let color = choose_color(g, item.controller, item.object)?;
    g.add_effect(item.object, creature, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], gains_protection_from_the_chosen_color),
    splice: Some(Splice::onto_arcane(cost("{W}"))),
    ..oracle::BLESSED_BREATH
};
