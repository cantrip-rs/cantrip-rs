use cantrip_api::*;
use cantrip_mechanics::escape;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[escape::way(mana("{4}{G}"), 3, "Escape—{4}{G}, Exile three other cards from your graveyard")],
    enters: Some(escape::escapes_with::<1>),
    ..oracle::LOATHSOME_CHIMERA
};
