use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice a creature." (CR 701.21a, 608.2d): the controller chooses among the creatures they
/// control, this one included, and is not asked when this is the only one. "Whenever you sacrifice a creature, draw a card." is a
/// sacrifice trigger (CR 603.10a), so it still sees this creature when this creature is the one sacrificed.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::sacrifice_a_creature, "At the beginning of your upkeep, sacrifice a creature."),
        triggered(triggers::YOU_SACRIFICE_A_CREATURE, effects::draw_a_card, "Whenever you sacrifice a creature, draw a card."),
    ],
    ..oracle::SMOTHERING_ABOMINATION
};
