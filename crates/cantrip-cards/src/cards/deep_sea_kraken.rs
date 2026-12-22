use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{2}{U}"), "Suspend 9\u{2014}{2}{U}"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell).functions_in(ZoneKinds::of(&[ZoneKind::Exile])),
            effects::remove_a_counter_from_this::<{ CounterKind::Time as usize }>,
            "Whenever an opponent casts a spell, if this card is suspended, remove a time counter from it.",
        )
        .condition(suspend::suspended),
    ],
    suspend: Some(SuspendDef { count: 9, cost: mana("{2}{U}") }),
    ..oracle::DEEP_SEA_KRAKEN
};
