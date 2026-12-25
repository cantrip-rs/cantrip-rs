use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::first_target_gains_flying, "{T}: Target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            effects::may_untap_this_if_tapped,
            "Whenever you cast a blue spell, you may untap this creature.",
        ),
    ],
    ..oracle::MERROW_LEVITATOR
};
