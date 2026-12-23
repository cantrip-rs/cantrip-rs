use cantrip_api::*;
use cantrip_mechanics::{effects, pump, top_of_library};
use cantrip_oracle as oracle;

/// "{2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's
/// mana value." The revealed card stays on top; an empty library has no mana value to add (X is 0).
fn scry_then_reveal_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::scry(g, item, 1)?;
    let top = top_of_library(g, item.controller, 1);
    let x = match top.first() {
        Some(&card) => {
            g.reveal(item.controller, &[card]);
            g.mana_value(card) as i32
        }
        None => 0,
    };
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}{R}"),
        scry_then_reveal_and_pump,
        "{2}{U}{R}: Scry 1, then reveal the top card of your library. This creature gets +X/+0 until end of turn, where X is that card's mana value. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)",
    )],
    ..oracle::STORMCHASER_CHIMERA
};
