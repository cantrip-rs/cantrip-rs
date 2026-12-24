use cantrip_api::*;
use cantrip_mechanics::{effects, monarch, target_player_sacrifices_a_creature, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            monarch::YOU_BECOME_THE_MONARCH,
            target_player_sacrifices_a_creature,
            "Whenever you become the monarch, target player sacrifices a creature of their choice.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::CUSTODI_LICH
};
