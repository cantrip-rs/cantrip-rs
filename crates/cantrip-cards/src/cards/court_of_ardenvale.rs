use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOUR_UPKEEP};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If you're the monarch, return that permanent card to the battlefield instead" is read as the ability resolves (CR 608.2c),
/// not as an intervening "if" (CR 603.4): the card goes to the battlefield only if its controller is the monarch then.
fn return_to_battlefield_if_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().player(item.controller).monarch {
        effects::return_first_target_to_battlefield(g, item)
    } else {
        effects::return_first_target_to_hand(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this enchantment enters, you become the monarch."),
        triggered(
            YOUR_UPKEEP,
            return_to_battlefield_if_monarch,
            "At the beginning of your upkeep, return target permanent card with mana value 3 or less from your graveyard to your hand. If you're the monarch, return that permanent card to the battlefield instead.",
        )
        .targets(&[targets::PERMANENT_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::COURT_OF_ARDENVALE
};
