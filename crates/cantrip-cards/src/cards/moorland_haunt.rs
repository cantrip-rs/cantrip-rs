use cantrip_api::*;
use cantrip_mechanics::{targets::filters, tokens};
use cantrip_oracle as oracle;

/// "{W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying." The exiled card
/// is part of the cost (CR 602.2b, 601.2h): with no creature card in the graveyard the cost can't be paid, so the ability can't be
/// activated at all (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{W}{U}, {T}").and(exile_from_graveyard_of(1, filters::creature)),
            tokens::create_white_flying_spirits::<1>,
            "{W}{U}, {T}, Exile a creature card from your graveyard: Create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::MOORLAND_HAUNT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
