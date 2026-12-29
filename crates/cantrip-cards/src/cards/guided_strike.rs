use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains first strike until end of turn. Draw a card." (CR 611.2a, 121.1): the shared helper gives
/// the pump and the keyword, then draws. An illegal target stops all of it (CR 608.2b).
fn guided_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_then_draw_a_card(g, item, 1, 0, Keyword::FirstStrike)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], guided_strike), ..oracle::GUIDED_STRIKE };
