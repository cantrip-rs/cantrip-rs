use cantrip_api::*;
use cantrip_mechanics::{copy, history, triggers};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any permanent that entered this turn" (CR 614.1c, 707.2): a choice, not a target
/// (CR 608.2d), among the permanents on the battlefield, any player's, whose object entered it this turn (CR 400.7). This creature is
/// not on the battlefield yet, so it is none of them; with none, nothing is asked.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let candidates: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| history::entered_this_turn(g.history(), id)).collect();
    copy::enter_as_copy_of_one_of(g, entry, &candidates, |_, values| values, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { abilities: &[triggers::CASCADE], enters_as_copy: Some(enter_as_copy), ..oracle::SAKASHIMAS_PROTEGE };
