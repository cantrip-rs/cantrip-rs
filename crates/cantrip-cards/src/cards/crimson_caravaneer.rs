use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, create a Junk token." (CR 510.2, 603.2, 111.10t): one Junk for each
/// such event, and damage to a creature or a planeswalker does not count.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        tokens::create_a_junk_token,
        "Whenever this creature deals combat damage to a player, create a Junk token.",
    )],
    ..oracle::CRIMSON_CARAVANEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
