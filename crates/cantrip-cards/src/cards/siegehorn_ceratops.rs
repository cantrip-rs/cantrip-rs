use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "put two +1/+1 counters on it" (CR 122.1): it must survive the damage to get them; a creature that died to the damage is a
/// new object in the graveyard and gets nothing (CR 400.7). Enrage: CR 207.2c, 603.2c, 510.2.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        effects::two_plus_one_counters_on_this,
        "Enrage \u{2014} Whenever this creature is dealt damage, put two +1/+1 counters on it. (It must survive the damage to get the counters.)",
    )],
    ..oracle::SIEGEHORN_CERATOPS
};
