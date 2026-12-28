use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target blue spell." (CR 115.1a, 701.6): a spell on the stack that is blue, whatever else it is.
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::spell_of_either_color::<{ Color::Blue as u8 }, { Color::Blue as u8 }>()],
        effects::counter_first_target,
    ),
    ..oracle::GAINSAY
};
