use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, mana, targets, undying};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_loses_life::<2>, "When this creature enters, target opponent loses 2 life.").targets(&[targets::OPPONENT]),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::GERALFS_MESSENGER
};
