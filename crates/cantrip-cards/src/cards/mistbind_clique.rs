use cantrip_api::*;
use cantrip_mechanics::{champion, effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::A_FAERIE,
        champion::WHEN_THIS_LEAVES,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, champion::a_subtype_is_championed_with_this::<{ lands::sub(Subtype::Faerie) }>),
            effects::tap_all_lands_first_target_player_controls,
            "When a Faerie is championed with this creature, tap all lands target player controls.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::MISTBIND_CLIQUE
};
