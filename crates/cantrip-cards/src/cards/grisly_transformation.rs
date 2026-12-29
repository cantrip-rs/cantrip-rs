use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this Aura enters, draw a card" (CR 603.6a, 121.1): the card's controller draws one card when the Aura enters the battlefield.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, effects::draw_a_card, "When this Aura enters, draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::have_intimidate,
        "Enchanted creature has intimidate.",
    )],
    ..oracle::GRISLY_TRANSFORMATION
};
