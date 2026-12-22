use cantrip_api::*;
use cantrip_mechanics::{effects, escape, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Target player loses 2 life." (CR 119.3)
    spell: spell(&[targets::PLAYER], effects::target_player_loses_life::<2>),
    // "Escape—{3}{B}, Exile three other cards from your graveyard." (CR 702.138a)
    ways: &[escape::way(mana("{3}{B}"), 3, "Escape—{3}{B}, Exile three other cards from your graveyard.")],
    ..oracle::FRUIT_OF_TIZERUS
};
