use cantrip_api::*;
use cantrip_mechanics::{not_your_turn, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_YOUR_SECOND_SPELL,
            |g, item| tokens::investigate(g, item.controller),
            "Whenever you cast your second spell each turn, investigate.",
        ),
        mana_ability(TAP, add_n(Mana::C, 2), "{T}: Add {C}{C}. Activate only during an opponent's turn.").condition(not_your_turn),
    ],
    ..oracle::LAVINIA_FOIL_TO_CONSPIRACY
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
