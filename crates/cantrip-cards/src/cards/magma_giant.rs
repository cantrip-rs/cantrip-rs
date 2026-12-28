use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 2 damage to each creature and each player" (CR 603.6a, 120.3): the damage is dealt to
/// every creature, this one included, and every player, all at once.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::damage_each_creature_and_player::<2>,
        "When this creature enters, it deals 2 damage to each creature and each player.",
    )],
    ..oracle::MAGMA_GIANT
};
