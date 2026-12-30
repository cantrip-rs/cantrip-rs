use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "If you created a token this turn" (CR 603.4): the intervening "if", asked of the history, so a token created earlier this turn and
/// since gone still counts (as Idol of Oblivion's ruling).
fn you_created_a_token_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    history::created_a_token_this_turn(q, asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        |g, item| effects::draw(g, item, 1),
        "At the beginning of each end step, if you created a token this turn, draw a card.",
    )
    .condition(you_created_a_token_this_turn)],
    ..oracle::BENNIE_BRACKS_ZOOLOGIST
};
