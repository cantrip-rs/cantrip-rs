use cantrip_api::*;
use cantrip_mechanics::{choose_color, radiance, targets};
use cantrip_oracle as oracle;

/// "Choose a color. Target creature and each other creature that shares a color with it gain protection from the chosen color
/// until end of turn." (CR 702.16b): the color is chosen as the spell resolves (CR 608.2d), and need not be one of theirs.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    radiance::until_end_of_turn(g, item, EffectKind::Protection(ColorSet::of(color)));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::BATHE_IN_LIGHT };
