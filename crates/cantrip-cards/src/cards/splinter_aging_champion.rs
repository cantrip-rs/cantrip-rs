use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::destroy_first_target, "When Splinter enters, destroy up to one target tapped creature.")
            .targets(&[targets::TAPPED_CREATURE.between(0, 1)]),
        // "Another target player" is any player but the controller (CR 115.1), as "target opponent" is; Splinter's last controller
        // is "you", whoever owns it (CR 603.10a).
        triggered(THIS_LEAVES, effects::you_and_first_target_player_each_draw::<1>, "When Splinter leaves the battlefield, you and another target player each draw a card.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::SPLINTER_AGING_CHAMPION
};
