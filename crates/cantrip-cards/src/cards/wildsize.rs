use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 and gains trample until end of turn. Draw a card." (CR 611.2a, 121.1): the shared helper gives the
/// pump and the keyword, then draws. An illegal target stops all of it (CR 608.2b).
fn wildsize(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_then_draw_a_card(g, item, 2, 2, Keyword::Trample)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], wildsize), ..oracle::WILDSIZE };
