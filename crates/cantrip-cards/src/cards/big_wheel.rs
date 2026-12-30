use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, you may discard a card. If you do, draw a card" (CR 603.6a, 701.9, 121.1).
fn may_discard_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_discard_to_draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_discard_then_draw, "When this Vehicle enters, you may discard a card. If you do, draw a card."),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::BIG_WHEEL
};
