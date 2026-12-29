use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[
        ability(cost("{1}").and(discard_cards(1)), effects::plus_one_counter_on_this, "{1}, Discard a card: Put a +1/+1 counter on this creature."),
        ability(remove_counters(CounterKind::PlusOne, 2), effects::draw_a_card, "Remove two +1/+1 counters from this creature: Draw a card."),
    ],
    ..oracle::MINDLESS_AUTOMATON
};
