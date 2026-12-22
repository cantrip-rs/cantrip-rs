use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "put a +1/+1 counter on it" (CR 122.1): it must survive the damage to get the counter. Flash (CR 702.8) is the card's
/// keyword, from its characteristics. Enrage: CR 207.2c, 603.2c, 510.2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::plus_one_counter_on_this,
        "Enrage \u{2014} Whenever this creature is dealt damage, put a +1/+1 counter on it. (It must survive the damage to get the counter.)",
    )],
    ..oracle::SNAPPING_SAILBACK
};
