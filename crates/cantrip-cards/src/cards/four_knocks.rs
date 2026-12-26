use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<4>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::YOUR_FIRST_MAIN_PHASE, |g, item| effects::draw(g, item, 1), "At the beginning of your first main phase, draw a card."),
    ],
    ..oracle::FOUR_KNOCKS
};
