use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, plus_one_counter_on_equipped_creature_if_it_is};
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            plus_one_counter_on_equipped_creature_if_it_is::<{ Color::White as u8 }>,
            "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's white.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Equipped creature has vigilance.")],
    ..oracle::RING_OF_THUNE
};
