use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -2/-2 until end of turn. Landfall — If you had a land enter the battlefield under your control this
/// turn, that creature gets -4/-4 until end of turn instead." (CR 611.2a, 608.2h): one modifier only, the land looked at as
/// this resolves.
fn minus_two_or_minus_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::land_entered_under_control_this_turn(g.history(), item.controller) {
        effects::target_creature_gets::<-4, -4>(g, item)
    } else {
        effects::target_creature_gets::<-2, -2>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], minus_two_or_minus_four), ..oracle::TOMB_HEX };
