use cantrip_api::*;
use cantrip_mechanics::persist;
use cantrip_mechanics::statics::{has_delayed_ability, have_flying, itself_while_you_control_a_creature_of_color};
use cantrip_oracle as oracle;

/// The persist ability is the card's `delayed` ability 0, given by `has_delayed_ability::<0>` only while its controller controls a
/// black creature (CR 702.79a, 613.1f). Flying (layer 6) is given while its controller controls a blue creature (CR 702.9a).
pub static CARD: CardDef = CardDef {
    delayed: &[persist::trigger(
        "Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)",
    )],
    statics: &[
        static_ability(
            Layer::Ability,
            itself_while_you_control_a_creature_of_color::<{ Color::Blue as u8 }>,
            have_flying,
            "This creature has flying as long as you control a blue creature.",
        ),
        static_ability(
            Layer::Ability,
            itself_while_you_control_a_creature_of_color::<{ Color::Black as u8 }>,
            has_delayed_ability::<0>,
            "This creature has persist as long as you control a black creature.",
        ),
    ],
    ..oracle::WINGRATTLE_SCARECROW
};
