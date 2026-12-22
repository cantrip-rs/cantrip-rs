use cantrip_api::*;
use cantrip_mechanics::{hand, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, look at target opponent's hand." (CR 603.2, 115.1): the ability's controller alone sees it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hand::look_at_target_players_hand, "When this creature enters, look at target opponent's hand.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::WU_SCOUT
};
