use cantrip_api::*;
use cantrip_mechanics::attach::{equip, plus_one_counter_on_equipped_creature_if_it_is};
use cantrip_mechanics::{regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), regenerate::enchanted_creature, "{2}: Regenerate equipped creature."),
        triggered(
            triggers::YOUR_UPKEEP,
            plus_one_counter_on_equipped_creature_if_it_is::<{ Color::Black as u8 }>,
            "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's black.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    ..oracle::RING_OF_XATHRID
};
