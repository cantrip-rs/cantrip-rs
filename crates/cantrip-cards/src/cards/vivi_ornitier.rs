use cantrip_api::*;
use cantrip_mechanics::{effects, your_turn};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Add X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power" (CR 106.1b, 605.3c-d): X is
        // its power as the mana is added, and each mana is a color of its own choosing. With no power it adds nothing, and
        // asks nothing.
        mana_ability(Cost::NONE, cantrip_mechanics::mana::current_power_in_any_combination::<0b01010>(), "{0}: Add X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power. Activate only during your turn and only once each turn.")
            .condition(your_turn)
            .once_each_turn(),
        triggered(cantrip_mechanics::triggers::NONCREATURE_SPELL_YOU_CAST, effects::plus_one_counter_on_this_and_it_damages_each_opponent, "Whenever you cast a noncreature spell, put a +1/+1 counter on Vivi Ornitier and it deals 1 damage to each opponent."),
    ],
    ..oracle::VIVI_ORNITIER
};
