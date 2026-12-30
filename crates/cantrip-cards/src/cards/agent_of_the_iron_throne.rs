use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Commander creatures you own have 'Whenever an artifact or creature you control is put into a graveyard from the
/// battlefield, each opponent loses 1 life'" (CR 613.1f, 603.10a): "you" is the controller of the creature that has the
/// ability; an artifact creature is one object and one event, and the creature itself counts as it leaves.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
        effects::each_opponent_loses_1_life,
        "Whenever an artifact or creature you control is put into a graveyard from the battlefield, each opponent loses 1 life.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever an artifact or creature you control is put into a graveyard from the battlefield, each opponent loses 1 life.\"",
    )],
    ..oracle::AGENT_OF_THE_IRON_THRONE
};
