use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS};
use cantrip_mechanics::{effects, history, scry};
use cantrip_oracle as oracle;

/// "Draw three cards if three or more creatures died this turn" (CR 608.2c, 700.4): the "if" comes after the instruction, so it is
/// no condition of the trigger (CR 603.4) and is asked only as the ability resolves. Inga herself, creatures that died with her and
/// those that died with the ability on the stack all count, whoever controlled them (the ruling).
fn draw_three_if_three_creatures_died(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::creatures_died_this_turn(g, None) >= 3 {
        effects::draw(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| scry(g, item.controller, item.object, 3), "When Inga Rune-Eyes enters, scry 3."),
        triggered(
            THIS_DIES,
            draw_three_if_three_creatures_died,
            "When Inga Rune-Eyes dies, draw three cards if three or more creatures died this turn.",
        ),
    ],
    ..oracle::INGA_RUNE_EYES
};
