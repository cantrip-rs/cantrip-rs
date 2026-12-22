use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks a creature with flying, put a +1/+1 counter on this creature at end of combat." (CR 603.7): the
/// trigger sets up the card's delayed ability number 0 for the end of combat step, which puts the counter on this creature if it
/// is still on the battlefield (CR 400.7). Reach (CR 702.17) comes from the printed characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS_A_CREATURE_WITH_FLYING,
        delayed::at_end_of_combat_about_this,
        "Whenever this creature blocks a creature with flying, put a +1/+1 counter on this creature at end of combat.",
    )],
    delayed: &[delayed_trigger(effects::plus_one_counter_on_this, "Put a +1/+1 counter on this creature.")],
    ..oracle::FROSTWEB_SPIDER
};
