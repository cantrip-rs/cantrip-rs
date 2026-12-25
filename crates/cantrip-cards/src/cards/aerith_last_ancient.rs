use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Raise": return the target creature card from your graveyard to your hand, or to the battlefield if you gained 7 or more life
/// this turn (CR 608.2b, 119.3). The life gained is
/// counted as the ability resolves, every gain of the turn together; losses do not reduce it.
fn raise(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().life_gained(item.controller) >= 7 {
        effects::return_first_target_to_battlefield(g, item)
    } else {
        effects::return_first_target_to_hand(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        raise,
        "Raise — At the beginning of your end step, if you gained life this turn, return target creature card from your graveyard to your hand. If you gained 7 or more life this turn, return that card to the battlefield instead.",
    )
    .condition(history::you_gained_life_this_turn)
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::AERITH_LAST_ANCIENT
};
