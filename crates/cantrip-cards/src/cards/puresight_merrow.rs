use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library};
use cantrip_oracle as oracle;

const EXILE: Question = Question::new("ExileTopCard", "exile the top card of your library?", "", "Exile it", "Leave it");

/// "Look at the top card of your library. You may exile that card." An empty library shows nothing and asks nothing.
fn look_and_may_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&top) = top_of_library(g, item.controller, 1).first() else { return Ok(()) };
    g.look_at(item.controller, &[top]);
    g.end_sentence();
    if effects::ask_may(g, item.controller, top, Purpose::Ask(&EXILE))? {
        g.exile(top);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W/U}, {Q}"), look_and_may_exile, "{W/U}, {Q}: Look at the top card of your library. You may exile that card.")],
    ..oracle::PURESIGHT_MERROW
};
