use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::target_player_mills::<4>, "When this creature enters, target player mills four cards.")
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::HOMARID_EXPLORER
};
