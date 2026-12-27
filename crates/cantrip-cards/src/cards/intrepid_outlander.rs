use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::this_attacks_having_attacked_with_total_power_six),
            effects::venture_into_the_dungeon,
            "Pack tactics \u{2014} Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, venture into the dungeon.",
        ),
    ],
    ..oracle::INTREPID_OUTLANDER
};
