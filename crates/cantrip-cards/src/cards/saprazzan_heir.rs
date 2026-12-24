use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

static MAY_DRAW_THREE: Question = Question::new("Draw", "draw three cards?", "", "Draw three", "Don't draw");

/// "Whenever this creature becomes blocked, you may draw three cards." (CR 509.1h, 603.2, 121.3): asked once however many
/// creatures block it (the ruling on Saprazzan Heir), so the trigger fires only on becoming blocked.
fn may_draw_three_when_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw(g, item.controller, item.object, 3, &MAY_DRAW_THREE)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        may_draw_three_when_blocked,
        "Whenever this creature becomes blocked, you may draw three cards.",
    )],
    ..oracle::SAPRAZZAN_HEIR
};
