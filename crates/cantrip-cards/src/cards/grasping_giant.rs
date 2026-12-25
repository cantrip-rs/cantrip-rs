use cantrip_api::*;
use cantrip_mechanics::{exile_subject_until_leaves, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        exile_subject_until_leaves,
        "Whenever this creature becomes blocked by a creature, exile that creature until this creature leaves the battlefield.",
    )],
    ..oracle::GRASPING_GIANT
};
