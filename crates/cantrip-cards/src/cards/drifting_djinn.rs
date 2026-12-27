use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}." (CR 603.1, 118.12): its controller is asked
/// to pay as the trigger resolves, and the creature is sacrificed if they do not (CR 701.21a). Cycling is CR 702.29a.
fn sacrifice_unless_pay_one_u(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_this_unless_pay(g, item, cost("{1}{U}"))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, sacrifice_unless_pay_one_u, "At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}."),
        triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)"),
    ],
    ..oracle::DRIFTING_DJINN
};
