use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_zombies::<3>),
    abilities: &[
        triggers::cycling(mana("{3}{B}"), "Cycling {3}{B} ({3}{B}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, tokens::create_zombies::<1>, "When you cycle this card, create a 2/2 black Zombie creature token."),
    ],
    ..oracle::STIR_THE_SANDS
};
