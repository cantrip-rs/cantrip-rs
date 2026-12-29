use cantrip_api::*;
use cantrip_mechanics::{effects, mana, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_loses_life::<1>, "When this land enters, target player loses 1 life.").targets(&[targets::PLAYER]),
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
    ],
    ..oracle::PIRANHA_MARSH
};
