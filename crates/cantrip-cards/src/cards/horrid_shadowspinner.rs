use cantrip_api::*;
use cantrip_mechanics::effects::may_draw;
use cantrip_mechanics::{discard_chosen, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Draw", "draw cards equal to this creature's power?", "If you do, discard that many cards", "Draw", "Don't draw");

/// "Whenever this creature attacks, you may draw cards equal to its power. If you do, discard that many cards." (CR 603.2, 608.2c):
/// its power is read as the choice is made, a negative one as 0 (CR 107.1b), and nothing is asked when there is no card to draw.
/// "If you do" is whether the player chose to draw (CR 118.12), and "that many" is that power, even if another effect changed the
/// number of cards drawn (the ruling).
fn may_draw_its_power_then_discard_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    if power > 0 && may_draw(g, item.controller, item.object, power, &ASK)? {
        discard_chosen(g, item.controller, item.object, power)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_draw_its_power_then_discard_that_many,
        "Whenever this creature attacks, you may draw cards equal to its power. If you do, discard that many cards.",
    )],
    ..oracle::HORRID_SHADOWSPINNER
};
