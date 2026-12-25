use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Damage dealt at once to several creatures or players is one event (CR 603.2c, 510.2). A Phantom that died in the combat is a
/// card in a graveyard, a new object the ability doesn't find (CR 400.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DEALS_COMBAT_DAMAGE,
        effects::return_this_to_hand,
        "When this creature deals combat damage, return it to its owner's hand. (Return it only if it survived combat.)",
    )
    .once_per_batch()],
    ..oracle::LEYLINE_PHANTOM
};
