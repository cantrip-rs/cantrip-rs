use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, effects};
use cantrip_oracle as oracle;

/// "Creatures you control get +X/+X until end of turn, where X is your devotion to green" (CR 700.5, 608.2h, 611.2c): X is counted
/// once as it resolves, green read through the words of this card's text (CR 612.2). The creatures are those you control as it
/// resolves, so a creature that enters later gets nothing.
fn creatures_get_plus_x_x_for_devotion_to_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let x = devotion(g, item.controller, green) as i32;
    effects::pump_creatures_you_control(g, item, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_get_plus_x_x_for_devotion_to_green),
    ..oracle::KLOTHYSS_DESIGN
};
