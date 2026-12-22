use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

use super::undercity::CARD as UNDERCITY;

/// "Search your library for up to two basic land cards and/or Gate cards, put them onto the battlefield tapped, then shuffle. You
/// take the initiative." (CR 701.23, 727.2): the search is the first sentence and the initiative, with its venture into Undercity,
/// the second.
fn search_then_take_the_initiative(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::search_for_up_to_two_basic_lands_and_gates_tapped(g, item)?;
    effects::take_the_initiative(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_then_take_the_initiative), ..oracle::EXPLORE_THE_UNDERDARK };

pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
