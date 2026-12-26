use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target player gains 4 life. Landfall — If you had a land enter the battlefield under your control this turn, that player gains 8
/// life instead." (CR 119.3, 608.2h): your land, looked at as the spell resolves; the target is the one who gains.
fn target_player_gains_four_or_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::land_entered_under_control_this_turn(g.history(), item.controller) {
        effects::target_player_gains::<8>(g, item)
    } else {
        effects::target_player_gains::<4>(g, item)
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], target_player_gains_four_or_eight), ..oracle::REST_FOR_THE_WEARY };
