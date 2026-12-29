use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, put a +1/+1 counter on this creature." (CR 603.2c, 700.4): mandatory, so the counter goes
/// on with no question; "another" leaves out this creature's own dying.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_DIES,
        effects::plus_one_counter_on_this,
        "Devourer of Souls \u{2014} Whenever another creature dies, put a +1/+1 counter on this creature.",
    )],
    ..oracle::VENOMCRAWLER
};
