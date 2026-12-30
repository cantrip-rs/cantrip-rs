use cantrip_api::*;
use cantrip_mechanics::{adapt, effects, triggers};
use cantrip_oracle as oracle;

const DRAW_TWO: Question = Question::new("DrawTwo", "draw two cards and lose 2 life?", "You lose 2 life only if you draw", "Draw two", "Don't");

/// "Whenever one or more +1/+1 counters are put on this creature, you may draw two cards. If you do, you lose 2 life." (CR 608.2d,
/// 121.1, 119.3): the life is lost only when the draw was chosen, and the controller draws first. A player who can't draw both cards can't
/// choose to (CR 121.2b).
fn may_draw_two_and_lose_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may_draw(g, item.controller, item.object, 2, &DRAW_TWO)? {
        return Ok(());
    }
    effects::draw(g, item, 2)?;
    g.end_sentence();
    effects::you_lose_life::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}"), adapt::adapt_this::<2>, "{2}{B}: Adapt 2."),
        triggered(
            triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS,
            may_draw_two_and_lose_2_life,
            "Whenever one or more +1/+1 counters are put on this creature, you may draw two cards. If you do, you lose 2 life.",
        ),
    ],
    ..oracle::FETID_GARGANTUA
};
