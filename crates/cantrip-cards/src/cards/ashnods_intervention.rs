use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gets +2/+0 and gains 'When this creature dies or is put into exile from the battlefield,
/// return it to its owner's hand.'" (CR 611.2a, 613.1f, 603.10a): the ability is the creature's, and it returns the card the
/// creature became, if it is still where it went (CR 400.7e).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_dies_trigger::<2, 0, 0>),
    delayed: &[triggered(
        triggers::THIS_DIES_OR_IS_EXILED,
        effects::return_what_it_became_to_hand,
        "When this creature dies or is put into exile from the battlefield, return it to its owner's hand.",
    )],
    ..oracle::ASHNODS_INTERVENTION
};
