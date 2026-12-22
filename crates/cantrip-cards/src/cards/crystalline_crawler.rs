use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "Remove a +1/+1 counter from this creature: Add one mana of any color." (CR 605.1a, 122.1): a mana ability, no tap or target.
/// "{T}: Put a +1/+1 counter on this creature." (CR 602.2) is a plain activated one, and the tap is its only cost.
pub static CARD: CardDef = CardDef {
    enters: Some(spent::enters_with_a_plus_one_counter_for_each_color_spent),
    abilities: &[
        mana_ability(
            remove_counters(CounterKind::PlusOne, 1),
            add_any_color(1),
            "Remove a +1/+1 counter from this creature: Add one mana of any color.",
        ),
        ability(TAP, effects::plus_one_counter_on_this, "{T}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::CRYSTALLINE_CRAWLER
};
