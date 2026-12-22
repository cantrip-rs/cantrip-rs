use cantrip_api::*;
use cantrip_mechanics::{effects, mana_value_x, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mana_value_x::shoal::<{ Color::Red as u8 }>("Exile a red card with mana value X from your hand")],
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_times::<1, 0>),
    ..oracle::BLAZING_SHOAL
};
