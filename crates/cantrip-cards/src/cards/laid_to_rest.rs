use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Human you control dies, draw a card." (CR 700.4, 603.10a): the Human as it last was on the battlefield, under the
/// controller it last had; the type is read through the words of this enchantment's text (CR 612).
/// "Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life." (CR 700.4, 603.10a, 119.3): the creature
/// is looked back on as it last was on the battlefield, so the counter it had at death counts.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Human) }>),
            effects::draw_a_card,
            "Whenever a Human you control dies, draw a card.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_with_a_plus_one_counter_dies),
            effects::gain_life_amount::<2>,
            "Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.",
        ),
    ],
    ..oracle::LAID_TO_REST
};
