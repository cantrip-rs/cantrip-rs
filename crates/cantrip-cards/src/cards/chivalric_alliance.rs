use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
            |g, item| effects::draw(g, item, 1),
            "Whenever you attack with two or more creatures, draw a card.",
        ),
        ability(
            cost("{2}").and(discard_cards(1)),
            |g, item| tokens::create(g, item.controller, &tokens::KNIGHT_WHITE_BLUE, 1).map(|_| ()),
            "{2}, Discard a card: Create a 2/2 white and blue Knight creature token with vigilance.",
        ),
    ],
    ..oracle::CHIVALRIC_ALLIANCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT_WHITE_BLUE];
