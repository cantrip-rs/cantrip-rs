use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

/// "Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead" (CR 118.3, 701.21, 122.1a): a sacrifice with no mana
/// and no tap, so it works at any time it has priority. "Another" leaves Hammerhead itself out of the choice.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, filters::another_creature_or_artifact),
        effects::plus_one_counter_on_this,
        "Sacrifice another creature or artifact: Put a +1/+1 counter on Hammerhead.",
    )],
    ..oracle::HAMMERHEAD_MAGGIA_BOSS
};
