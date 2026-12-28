use cantrip_api::*;
use cantrip_mechanics::{protection, targets};
use cantrip_oracle as oracle;

/// "Target creature gains protection from black until end of turn" (CR 702.16a, 611.2a): the color its text says now (CR 612.2).
fn target_gains_protection_from_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let black = g.words(item.object).color(Color::Black);
    g.add_effect(item.object, creature, EffectKind::Protection(ColorSet::of(black)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Black as u8 }>("Protection from black")],
    abilities: &[ability(
        cost("{W}"),
        target_gains_protection_from_black,
        "{W}: Target creature gains protection from black until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::OBSIDIAN_ACOLYTE
};
