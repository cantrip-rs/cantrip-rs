use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            triggers::THIS_LEAVES,
            effects::gain_life_for_each_counter_on_this::<{ CounterKind::Age as usize }, 1>,
            "When this creature leaves the battlefield, you gain life equal to the number of age counters on it.",
        ),
    ],
    ..oracle::REVERED_UNICORN
};
