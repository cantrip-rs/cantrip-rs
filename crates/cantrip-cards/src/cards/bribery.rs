use cantrip_api::*;
use cantrip_mechanics::{library, select, targets};
use cantrip_oracle as oracle;

/// "Search target opponent's library for a creature card and put that card onto the battlefield under your control. Then that
/// player shuffles." (CR 701.23a, 701.23b, 701.24a).
fn take_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::take_from_target_players_library_onto_battlefield(g, item, select::CREATURE_CARD)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], take_a_creature), ..oracle::BRIBERY };
