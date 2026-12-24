use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you control six or more artifacts, creatures
/// you control get +2/+2 until end of turn": both are conditions of the resolving ability (CR 608.2c), not intervening ifs, so
/// each is read as the ability resolves; the artifacts are counted for the ability's controller (CR 603.3a), and the second
/// count is read after the draw (CR 608.2c). The pump reaches the creatures you control as it resolves (CR 611.2c).
fn draw_if_three_artifacts_then_pump_if_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if artifacts_you_control(g, item.controller) >= 3 {
        g.draw(item.controller, 1);
    }
    if artifacts_you_control(g, item.controller) >= 6 {
        effects::creatures_you_control_get::<2, 2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        draw_if_three_artifacts_then_pump_if_six,
        "Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you control six or more artifacts, creatures you control get +2/+2 until end of turn.",
    )],
    ..oracle::SHURI_THE_BLACK_PANTHER
};
