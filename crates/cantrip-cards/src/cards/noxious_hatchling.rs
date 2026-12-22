use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a black spell" and "... a green spell" (CR 601.2i, 603.1): each cast of a spell of that color by its
/// controller removes one -1/-1 counter from this creature. A spell of both colors triggers both (the ruling), so two come off.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_minus_one_counters::<4>),
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Black as u8 }>),
            effects::remove_a_minus_one_counter_from_this,
            "Whenever you cast a black spell, remove a -1/-1 counter from this creature.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            effects::remove_a_minus_one_counter_from_this,
            "Whenever you cast a green spell, remove a -1/-1 counter from this creature.",
        ),
    ],
    ..oracle::NOXIOUS_HATCHLING
};
