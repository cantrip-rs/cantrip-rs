use cantrip_api::*;
use cantrip_mechanics::escape;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[escape::way(mana("{5}{G}{G}"), 4, "Escape—{5}{G}{G}, Exile four other cards from your graveyard")],
    enters: Some(escape::escapes_with::<3>),
    ..oracle::VORACIOUS_TYPHON
};
