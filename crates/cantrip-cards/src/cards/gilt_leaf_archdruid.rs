use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers, untapped_subtype_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Druid) }>),
            effects::may_draw_a_card,
            "Whenever you cast a Druid spell, you may draw a card.",
        ),
        ability(
            tap_untapped(7, untapped_subtype_you_control::<{ lands::sub(Subtype::Druid) }>),
            effects::gain_control_of_all_target_player_controls::<{ triggers::types::LAND }>,
            "Tap seven untapped Druids you control: Gain control of all lands target player controls.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::GILT_LEAF_ARCHDRUID
};
