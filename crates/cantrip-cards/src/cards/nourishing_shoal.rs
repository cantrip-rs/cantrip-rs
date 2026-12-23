use cantrip_api::*;
use cantrip_mechanics::{effects, mana_value_x};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mana_value_x::shoal::<{ Color::Green as u8 }>("Exile a green card with mana value X from your hand")],
    spell: spell(&[], effects::gain_x_life),
    ..oracle::NOURISHING_SHOAL
};
