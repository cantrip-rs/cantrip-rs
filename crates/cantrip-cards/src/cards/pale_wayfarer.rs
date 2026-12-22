use cantrip_api::*;
use cantrip_mechanics::{choose_color, targets};
use cantrip_oracle as oracle;

/// "Target creature gains protection from the color of its controller's choice until end of turn." The player who controls the
/// creature as the ability resolves chooses then (CR 608.2d), not the ability's controller.
fn protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chooser = g.controller(creature);
    let color = choose_color(g, chooser, item.object)?;
    g.add_effect(item.object, creature, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}{W}, {Q}"),
        protect,
        "{2}{W}{W}, {Q}: Target creature gains protection from the color of its controller's choice until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::PALE_WAYFARER
};
