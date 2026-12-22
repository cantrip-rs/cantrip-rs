use cantrip_api::*;
use cantrip_mechanics::{library, lands, regenerate, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: Regenerate this creature." (CR 701.19a) and "{6}, {T}: Search your library for a Mercenary permanent
/// card with mana value 6 or less, put it onto the battlefield, then shuffle." (CR 701.23, 701.24). The search is the shared
/// Mercenary-or-Rebel search, with Cateran Slaver (mana value 6) as its N edge.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            Cost::sacrifice(1, targets::filters::creature),
            regenerate::this_effect,
            "Sacrifice a creature: Regenerate this creature.",
        ),
        ability(
            cost("{6}, {T}"),
            library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Mercenary) }, 6>,
            "{6}, {T}: Search your library for a Mercenary permanent card with mana value 6 or less, put it onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::CATERAN_OVERLORD
};
