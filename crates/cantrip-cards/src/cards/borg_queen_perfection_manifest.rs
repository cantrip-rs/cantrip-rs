use cantrip_api::*;
use cantrip_mechanics::{assimilate, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        assimilate::assimilate_the_first_target,
        "When Borg Queen enters, assimilate target creature card from an opponent's graveyard.",
    )
    .targets(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD])],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_artifact_creatures,
        statics::plus_pt::<2, 0>,
        "Artifact creatures you control get +2/+0.",
    )],
    ..oracle::BORG_QUEEN_PERFECTION_MANIFEST
};
