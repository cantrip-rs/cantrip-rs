use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature gains protection from red until end of turn" (CR 702.16a): the color its text names (CR 612).
fn gains_protection_from_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let red = ColorSet::of(g.words(item.object).color(Color::Red));
    g.add_effect(item.object, item.object, EffectKind::Protection(red), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::EchoForNothing],
    abilities: &[ability(cost("{R}"), gains_protection_from_red, "{R}: This creature gains protection from red until end of turn.")],
    ..oracle::THICK_SKINNED_GOBLIN
};
