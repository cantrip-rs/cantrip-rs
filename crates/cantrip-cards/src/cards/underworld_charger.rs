use cantrip_api::*;
use cantrip_mechanics::escape;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    ways: &[escape::way(mana("{4}{B}"), 3, "Escape—{4}{B}, Exile three other cards from your graveyard")],
    enters: Some(escape::escapes_with::<2>),
    ..oracle::UNDERWORLD_CHARGER
};
