use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;


pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::this_connives, "When Madame Masque enters, she connives."),
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            tokens::create_villains::<1>,
            "Whenever you draw your second card each turn, create a 2/1 black Villain creature token with menace.",
        ),
    ],
    ..oracle::MADAME_MASQUE
};

pub static EXTRA: &[&CardDef] = &[&tokens::VILLAIN_2_1_BLACK_MENACE];
