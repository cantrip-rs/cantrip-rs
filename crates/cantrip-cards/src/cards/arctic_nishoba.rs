use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{G/W}")),
            "Cumulative upkeep {G} or {W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            triggers::THIS_DIES,
            effects::gain_life_for_each_counter_on_this::<{ CounterKind::Age as usize }, 2>,
            "When this creature dies, you gain 2 life for each age counter on it.",
        ),
    ],
    ..oracle::ARCTIC_NISHOBA
};
