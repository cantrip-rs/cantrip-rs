use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::creature_of_color::<{ Color::White as u8 }>()], effects::destroy_first_target_no_regen_then_draw),
    ..oracle::EXECUTE
};
