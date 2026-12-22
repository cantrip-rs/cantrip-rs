use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, target player mills two cards." (CR 701.17a, 608.2b)
        triggered(triggers::THIS_ENTERS, effects::target_player_mills::<2>, "When this creature enters, target player mills two cards.")
            .targets(&[targets::PLAYER]),
        // "When this creature dies, target creature you don't control gets -1/-1 until end of turn." (CR 603.10a, 608.2b, 611.2a)
        triggered(triggers::THIS_DIES, effects::target_creature_gets::<-1, -1>, "When this creature dies, target creature you don't control gets -1/-1 until end of turn.")
            .targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ..oracle::GNAWING_VERMIN
};
