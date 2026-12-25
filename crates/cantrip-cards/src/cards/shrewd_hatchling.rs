use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets, triggers};
use cantrip_oracle as oracle;

/// A spell that is both blue and red triggers both of the last two abilities (CR 603.2c), so it removes two counters.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_minus_one_counters::<4>),
    abilities: &[
        ability(
            cost("{U/R}"),
            combat::target_creature_cant_block_this_creature_this_turn,
            "{U/R}: Target creature can't block this creature this turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::remove_a_minus_one_counter_from_this,
            "Whenever you cast a blue spell, remove a -1/-1 counter from this creature.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::remove_a_minus_one_counter_from_this,
            "Whenever you cast a red spell, remove a -1/-1 counter from this creature.",
        ),
    ],
    ..oracle::SHREWD_HATCHLING
};
