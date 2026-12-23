use cantrip_api::*;
use cantrip_mechanics::{afflict, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        afflict::trigger::<2>("Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)"),
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            |g, item| effects::draw(g, item, 1),
            "Whenever this creature attacks and isn't blocked, draw a card.",
        ),
    ],
    ..oracle::ETERNAL_OF_HARSH_TRUTHS
};
