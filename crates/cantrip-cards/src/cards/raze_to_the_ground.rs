use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact. If its mana value was 1 or less, draw a card." (CR 608.2h): the mana value is read from the
/// artifact as the spell resolves, before it is destroyed.
fn destroy_and_draw_if_cheap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let cheap = g.mana_value(artifact) <= 1;
    destroy_target(g, item, 0);
    if cheap {
        g.end_sentence();
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], destroy_and_draw_if_cheap),
    ..oracle::RAZE_TO_THE_GROUND
};
