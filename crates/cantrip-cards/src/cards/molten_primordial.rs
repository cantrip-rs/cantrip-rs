use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "When this creature enters, for each opponent, gain control of up to one target creature that player controls until end of
/// turn. Untap those creatures. They gain haste until end of turn." (CR 603.1, 613.1b, 611.2a, 608.2b): one target chosen for each
/// opponent (CR 601.2c), none needed for an opponent with no creature; the creatures still legal are taken together. Haste is in
/// the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_and_haste_of_targets_until_end_of_turn,
        "When this creature enters, for each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures. They gain haste until end of turn.",
    )
    .targets(&[FOR_EACH_OPPONENT])],
    ..oracle::MOLTEN_PRIMORDIAL
};
