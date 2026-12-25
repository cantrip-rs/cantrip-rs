use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::DiscardACard,
            "Cumulative upkeep—Discard a card. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::THIS_DIES, effects::draw_for_each_counter_on_this::<{ CounterKind::Age as usize }>, "When this creature dies, draw a card for each age counter on it."),
    ],
    ..oracle::VEXING_SPHINX
};
