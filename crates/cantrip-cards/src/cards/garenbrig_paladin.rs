use cantrip_api::*;
use cantrip_mechanics::{combat, spent};
use cantrip_oracle as oracle;

/// Adamant (CR 207.2c): "If at least three green mana was spent to cast this spell, this creature enters with a +1/+1 counter on it"
/// (CR 614.1c). "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b) is a standing rule of the creature,
/// `combat::power_two_or_less_cant_block`, the same rule as Cavern Stomper's while it lasts.
pub static CARD: CardDef = CardDef {
    enters: Some(spent::adamant_plus_one_counter::<{ Mana::G as u8 }>),
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::GARENBRIG_PALADIN
};
