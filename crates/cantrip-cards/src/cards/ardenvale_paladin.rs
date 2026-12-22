use cantrip_api::*;
use cantrip_mechanics::spent;
use cantrip_oracle as oracle;

/// Adamant (CR 207.2c): "If at least three white mana was spent to cast this spell, this creature enters with a +1/+1 counter on it"
/// (CR 614.1c, 122.6). Only mana of that color counts (`spent::adamant_plus_one_counter`).
pub static CARD: CardDef = CardDef {
    enters: Some(spent::adamant_plus_one_counter::<{ Mana::W as u8 }>),
    ..oracle::ARDENVALE_PALADIN
};
