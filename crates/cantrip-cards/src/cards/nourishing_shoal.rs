use cantrip_api::*;
use cantrip_mechanics::mana_value_x;
use cantrip_oracle as oracle;

/// "You gain X life" (CR 107.3a, 119.3): the X announced, whichever cost was paid.
fn you_gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, i32::try_from(item.x).unwrap_or(i32::MAX));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mana_value_x::shoal::<{ Color::Green as u8 }>("Exile a green card with mana value X from your hand")],
    spell: spell(&[], you_gain_x_life),
    ..oracle::NOURISHING_SHOAL
};
