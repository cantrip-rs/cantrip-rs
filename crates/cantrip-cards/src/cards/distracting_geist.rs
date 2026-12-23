use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The front face's own ability and the one the back face gives the enchanted creature: a creature of the player that very
/// creature attacks (CR 508.5), not of just any opponent.
const TAPS_A_DEFENDER: AbilityDef = triggered(
    triggers::THIS_ATTACKS_SUBJECT,
    effects::tap_targets,
    "Whenever this creature attacks, tap target creature defending player controls.",
)
.targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]);

pub static BACK: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"Whenever this creature attacks, tap target creature defending player controls.\"",
    )],
    delayed: &[TAPS_A_DEFENDER],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::CLEVER_DISTRACTION
};

pub static CARD: CardDef = CardDef {
    abilities: &[TAPS_A_DEFENDER],
    ways: &[disturb::way(cost("{4}{W}"), "Disturb {4}{W}")],
    back: Some(&BACK),
    ..oracle::DISTRACTING_GEIST
};
