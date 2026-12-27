use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "For each opponent, gain control of up to one target creature that player controls until end of turn. Untap those creatures.
/// They gain haste until end of turn." (CR 613.1b, 608.2b, 611.2a, 702.10): a slot for each opponent; every target still legal as the
/// spell begins to resolve is taken, all at once, then they are untapped together, then given haste.
pub static CARD: CardDef = CardDef {
    spell: spell(&[FOR_EACH_OPPONENT], effects::gain_control_untap_and_haste_of_targets_until_end_of_turn),
    ..oracle::MASS_MUTINY
};
