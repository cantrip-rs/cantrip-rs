use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Commander creatures you own have 'When this creature enters or leaves the battlefield, draw a card.'" (CR 903.3, 613.1f,
/// 603.6): the ability is the creature's own, so its controller draws.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(triggers::THIS_ENTERS_OR_LEAVES, effects::draw_a_card, "When this creature enters or leaves the battlefield, draw a card.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"When this creature enters or leaves the battlefield, draw a card.\"",
    )],
    ..oracle::CANDLEKEEP_SAGE
};
