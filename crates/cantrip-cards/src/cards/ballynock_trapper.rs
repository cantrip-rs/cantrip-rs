use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::tap_targets, "{T}: Tap target creature.").targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            effects::may_untap_this_if_tapped,
            "Whenever you cast a white spell, you may untap this creature.",
        ),
    ],
    ..oracle::BALLYNOCK_TRAPPER
};
