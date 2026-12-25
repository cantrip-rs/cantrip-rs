use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control" (CR 607.2a):
/// the cards exiled with this creature by its enters ability, and no others.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_a_land_you_control, "When this creature enters, exile a land you control."),
        triggered(triggers::THIS_LEAVES, effects::return_exiled_to_battlefield, "When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
    ],
    ..oracle::WORMFANG_TURTLE
};
