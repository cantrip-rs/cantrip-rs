use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

static MAY_DRAW_TWO: Question = Question::new("Draw", "draw two cards?", "", "Draw two", "Don't draw");

/// "Whenever this creature becomes blocked, you may draw two cards." (CR 509.1h, 603.2, 121.3): the controller is asked once, and
/// a blocked creature alone triggers it (an unblocked attack asks nothing).
fn may_draw_two_when_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_draw(g, item.controller, item.object, 2, &MAY_DRAW_TWO)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        may_draw_two_when_blocked,
        "Whenever this creature becomes blocked, you may draw two cards.",
    )],
    ..oracle::DRELNOCH
};
