use cantrip_api::*;
use cantrip_mechanics::{damage_target, flashback, sunburst, targets};
use cantrip_oracle as oracle;

/// Converge (CR 207.2c): "Kaleidoscorch deals X damage to any target, where X is the number of colors of mana spent to cast this
/// spell." Only the number of colors counts (`sunburst::colors_spent`), so one color spent five times gives one. A target that is
/// gone when it resolves takes nothing (CR 608.2b). Flashback {4}{R} (CR 702.34a).
fn kaleidoscorch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = sunburst::colors_spent(g, item.object) as u32;
    damage_target(g, item, 0, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], kaleidoscorch),
    ways: &[flashback::way(cost("{4}{R}"), "Flashback {4}{R}")],
    ..oracle::KALEIDOSCORCH
};
