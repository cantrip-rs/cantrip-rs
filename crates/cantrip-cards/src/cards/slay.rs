use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target green creature. It can't be regenerated. Draw a card." (CR 701.8a, 701.19c, 121.1): the card is drawn whether or not
/// the creature was destroyed; with its only target illegal the spell does nothing and no card is drawn (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::creature_of_color::<{ Color::Green as u8 }>()], effects::destroy_first_target_no_regen_then_draw),
    ..oracle::SLAY
};
