use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, triggers};
use cantrip_oracle as oracle;

static DRAW_PER_EXPERIENCE: Question =
    Question::new("Draw", "draw a card for each experience counter you have?", "If you do, discard a card", "Draw", "Don't draw");

/// "Whenever Katara attacks, you may draw a card for each experience counter you have. If you do, discard a card." (CR 121.2, 121.3,
/// 608.2c): the number is counted as the ability resolves and the choice is all or nothing, one "may" for the whole draw. With no
/// experience counter there is no card to draw, so nothing is asked and "if you do" is false (as Armor Wars' draw). A player who
/// can't draw that many (CR 121.3) is not offered the choice. A yes draws every card, then one card is discarded.
fn draw_per_experience_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = g.state().player(you).experience();
    if count > 0 && effects::may_draw(g, you, item.object, count, &DRAW_PER_EXPERIENCE)? {
        discard_chosen(g, you, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPELL_YOU_CAST_DURING_AN_OPPONENTS_TURN,
            effects::get_an_experience_counter,
            "Whenever you cast a spell during an opponent's turn, you get an experience counter.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            draw_per_experience_then_discard,
            "Whenever Katara attacks, you may draw a card for each experience counter you have. If you do, discard a card.",
        ),
    ],
    ..oracle::KATARA_WATERBENDING_MASTER
};
