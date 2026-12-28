use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature gains protection from red until end of turn" (CR 702.16a, 611.2a): the color its text says now (CR 612.2).
fn gains_protection_from_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let red = g.words(item.object).color(Color::Red);
    g.add_effect(item.object, item.object, EffectKind::Protection(ColorSet::of(red)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        gains_protection_from_red,
        "{R}: This creature gains protection from red until end of turn.",
    )],
    ..oracle::KEEPER_OF_KOOKUS
};
