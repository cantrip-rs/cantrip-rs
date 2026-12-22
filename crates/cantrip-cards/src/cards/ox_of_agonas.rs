use cantrip_api::*;
use cantrip_mechanics::{effects, escape, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::discard_hand_then_draw(g, item, 3), "When this creature enters, discard your hand, then draw three cards.")],
    ways: &[escape::way(mana("{R}{R}"), 8, "Escape—{R}{R}, Exile eight other cards from your graveyard")],
    enters: Some(escape::escapes_with::<1>),
    ..oracle::OX_OF_AGONAS
};
