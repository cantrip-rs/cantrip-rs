use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "When this creature dies and when you discard this card, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")";

/// "When this creature dies and when you discard this card, create a Food token." (CR 603.2, 111.10b): one sentence with two
/// trigger conditions, each its own ability. The death is looked back at from the battlefield (CR 603.10a); the discard triggers
/// in whatever zone the card ends in (CR 113.6k).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, tokens::create_a_food_token, TEXT),
        triggered(triggers::YOU_DISCARD_THIS, tokens::create_a_food_token, TEXT).functions_in(WHERE_A_DISCARD_ENDS),
    ],
    ..oracle::BARTERED_COW
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
