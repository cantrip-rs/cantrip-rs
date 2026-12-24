use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever you cast a red spell, this creature deals 3 damage to target player or planeswalker." (CR 603.2, 120.3)
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::damage_first_target::<3>,
            "Whenever you cast a red spell, this creature deals 3 damage to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        // "Whenever you cast a white spell, you gain 3 life." (CR 603.2, 119.3)
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::White as u8 }>),
            effects::gain_three_life,
            "Whenever you cast a white spell, you gain 3 life.",
        ),
    ],
    statics: &[
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::Red as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other red creatures you control get +1/+1.",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_creatures_of_color_you_control::<{ Color::White as u8 }>,
            statics::plus_pt::<1, 1>,
            "Other white creatures you control get +1/+1.",
        ),
    ],
    ..oracle::BALEFIRE_LIEGE
};
