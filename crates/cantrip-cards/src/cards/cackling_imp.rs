use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_player_loses_life::<1>, "{T}: Target player loses 1 life.").targets(&[targets::PLAYER])],
    ..oracle::CACKLING_IMP
};
