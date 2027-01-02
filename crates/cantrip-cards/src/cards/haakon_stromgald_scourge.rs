use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, graveyards, lands};
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "You may cast this card from your graveyard" is the core's (`Keyword::CastFromYourGraveyard`).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CastFromYourGraveyard]),
    // "... but not from anywhere else" (CR 601.3), whatever else would let it be cast.
    cast_only_if: Some(graveyards::this_card_is_in_your_graveyard),
    granted_ways: &[GrantedWay {
        text: "As long as Haakon is on the battlefield, you may cast Knight spells from your graveyard.",
        cost: cast_from_your_graveyard::card_of_subtype::<{ lands::sub(Subtype::Knight) }>,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[triggered(THIS_DIES, effects::you_lose_life::<2>, "When Haakon dies, you lose 2 life.")],
    ..oracle::HAAKON_STROMGALD_SCOURGE
};
