use cantrip_api::*;
use cantrip_mechanics::{exile_and_return_target_0, targets};
use cantrip_oracle as oracle;

/// "Exile target creature or enchantment, then return it to the battlefield under its owner's control." (CR 701.13, 400.7,
/// 111.7, 303.4f): `exile_and_return_target_0` - a token doesn't come back, an Aura chooses what it enchants as it does.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_or_enchantment)], exile_and_return_target_0),
    ..oracle::FLICKER_OF_FATE
};
