use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, target player discards a card." (CR 701.9a, 603.10a): any player may be the target, its controller too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::target_player_discards::<1>, "When this creature dies, target player discards a card.")
        .targets(&[targets::PLAYER])],
    ..oracle::ROTTENHEART_GHOUL
};
