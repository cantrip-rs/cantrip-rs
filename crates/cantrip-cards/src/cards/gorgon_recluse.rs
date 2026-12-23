use cantrip_api::*;
use cantrip_mechanics::{delayed, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked_by_nonblack_creature),
        delayed::destroy_that_creature_at_end_of_combat,
        TEXT,
    )],
    delayed: &[delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT],
    madness: Some(mana("{B}{B}")),
    ..oracle::GORGON_RECLUSE
};
