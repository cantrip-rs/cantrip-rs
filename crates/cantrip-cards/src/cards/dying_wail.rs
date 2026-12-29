use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[
        triggered(ATTACHED_CREATURE_DIES_ABOUT_IT, effects::target_player_discards::<2>, "When enchanted creature dies, target player discards two cards.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::DYING_WAIL
};
