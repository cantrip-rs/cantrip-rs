use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Return that card to the battlefield instead" if you gained life this turn (CR 608.2c): the life is counted as the trigger
/// resolves, and the same target either goes to the battlefield under your control or to your hand. The target is the one the
/// trigger chose; nothing returns if it is no longer a legal card.
fn return_to_hand_or_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::gained_life_this_turn(g, item.controller) {
        effects::return_first_target_to_battlefield(g, item)
    } else {
        effects::return_first_target_to_hand(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, return_to_hand_or_battlefield, "When Doctor Jane Foster enters, return target creature card with mana value 3 or less from your graveyard to your hand. If you gained life this turn, return that card to the battlefield instead.")
            .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::DOCTOR_JANE_FOSTER
};
