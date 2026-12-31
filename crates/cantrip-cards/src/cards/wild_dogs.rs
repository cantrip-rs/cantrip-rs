use cantrip_api::*;
use cantrip_mechanics::{players, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            players::life_leader_gains_control_of_this,
            "At the beginning of your upkeep, if a player has more life than each other player, the player with the most life gains control of this creature.",
        )
        .condition(players::has_life_leader),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::WILD_DOGS
};
