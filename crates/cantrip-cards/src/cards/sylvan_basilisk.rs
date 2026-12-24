use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature becomes blocked by a creature, destroy that creature." (CR 509.3d, 603.2): about the blocker.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        effects::destroy_subject,
        "Whenever this creature becomes blocked by a creature, destroy that creature.",
    )],
    ..oracle::SYLVAN_BASILISK
};
