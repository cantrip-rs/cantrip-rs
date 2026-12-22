use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Shroud (CR 702.18a) is printed; split second (CR 702.61a) while it is on the stack, the core enforces it.
    keywords: Keywords::of(&[Keyword::Shroud, Keyword::SplitSecond]),
    abilities: &[triggered(
        triggers::AN_OPPONENT_MAKES_YOU_DISCARD_THIS,
        effects::return_this_to_hand,
        "When a spell or ability an opponent controls causes you to discard this card, return it to your hand.",
    )
    .functions_in(WHERE_A_DISCARD_ENDS)],
    ..oracle::QUAGNOTH
};
