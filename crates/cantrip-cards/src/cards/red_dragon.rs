use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Fire Breath \u{2014} When this creature enters, it deals 4 damage to each opponent." Each opponent is dealt 4 as the ability
/// resolves (CR 120.3); no target is chosen, and an opponent who has left the game is not dealt damage.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::damage_each_opponent_n::<4>,
        "Fire Breath \u{2014} When this creature enters, it deals 4 damage to each opponent.",
    )],
    ..oracle::RED_DRAGON
};
