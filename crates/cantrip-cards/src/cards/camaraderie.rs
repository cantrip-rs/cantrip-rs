use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects};
use cantrip_oracle as oracle;

/// "You gain X life and draw X cards, where X is the number of creatures you control." (CR 608.2h): X is counted once, as the
/// spell resolves. "Creatures you control get +1/+1 until end of turn." (CR 608.2c, 611.2c): a later sentence, on the
/// creatures you control then.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creatures_you_control(g, item.controller);
    g.gain_life(item.controller, x as i32);
    g.draw(item.controller, x as u32);
    g.end_sentence();
    effects::creatures_you_control_get::<1, 1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::CAMARADERIE };
