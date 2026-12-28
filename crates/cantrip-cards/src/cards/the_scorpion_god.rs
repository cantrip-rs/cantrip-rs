use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever a creature with a -1/-1 counter on it dies, draw a card." (CR 603.10a): one card for each creature, however many
        // counters it had (the ruling), this one included.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_with_counter_dies::<{ CounterKind::MinusOne as usize }>),
            effects::draw_a_card,
            "Whenever a creature with a -1/-1 counter on it dies, draw a card.",
        ),
        // "{1}{B}{R}: Put a -1/-1 counter on another target creature." (CR 122.1a, 602.2b)
        ability(cost("{1}{B}{R}"), effects::minus_one_counters_on_target::<1>, "{1}{B}{R}: Put a -1/-1 counter on another target creature.")
            .targets(&[targets::OTHER_CREATURE]),
        // "When The Scorpion God dies, return it to its owner's hand at the beginning of the next end step." (CR 603.7c, 400.7)
        triggered(
            triggers::THIS_DIES,
            delayed::at_next_end_step_about_what_it_became::<0>,
            "When The Scorpion God dies, return it to its owner's hand at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return it to its owner's hand.")],
    ..oracle::THE_SCORPION_GOD
};
