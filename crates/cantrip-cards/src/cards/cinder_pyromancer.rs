use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::may_untap_this_if_tapped,
            "Whenever you cast a red spell, you may untap this creature.",
        ),
    ],
    ..oracle::CINDER_PYROMANCER
};
