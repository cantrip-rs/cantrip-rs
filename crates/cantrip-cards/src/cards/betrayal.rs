use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::ATTACHED_PERMANENT_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature becomes tapped, you draw a card." (CR 603.2): the controller of the Aura draws.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_AN_OPPONENT_CONTROLS),
    abilities: &[triggered(
        ATTACHED_PERMANENT_BECOMES_TAPPED,
        effects::draw_a_card,
        "Whenever enchanted creature becomes tapped, you draw a card.",
    )],
    ..oracle::BETRAYAL
};
