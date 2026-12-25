use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature." (CR 603.2c, 122.1): one trigger for the
/// cards that left together. "When this creature dies, you gain life equal to its power." (CR 119.3, 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CARDS_LEAVE_YOUR_GRAVEYARD,
            effects::plus_one_counter_on_this,
            "Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature.",
        )
        .once_per_batch(),
        triggered(
            triggers::THIS_DIES,
            effects::gain_life_equal_to_its_power,
            "When this creature dies, you gain life equal to its power.",
        ),
    ],
    ..oracle::WILLOW_GEIST
};
