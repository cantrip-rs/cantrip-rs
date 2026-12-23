use cantrip_api::*;
use cantrip_mechanics::{effects, learn, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell), effects::sacrifice_self, "When this creature becomes the target of a spell, sacrifice it."),
        triggered(
            triggers::THIS_DIES,
            learn::learn,
            "When this creature dies, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)",
        ),
    ],
    ..oracle::DREAM_STRIX
};
