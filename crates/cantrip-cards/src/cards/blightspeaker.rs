use cantrip_api::*;
use cantrip_mechanics::{effects, library, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::target_player_loses_life::<1>, "{T}: Target player loses 1 life.").targets(&[targets::PLAYER]),
        ability(
            cost("{4}, {T}"),
            library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Rebel) }, 3>,
            "{4}, {T}: Search your library for a Rebel permanent card with mana value 3 or less, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::BLIGHTSPEAKER
};
