use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}, Pay 1 life: Draw a card, then discard a card." (CR 119.4, 121.1, 701.9a, 608.2c): the life is paid as a cost, then the
/// draw is done before the controller chooses a card to discard.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(life(1)),
        effects::draw_then_discard::<1, 1>,
        "{1}, Pay 1 life: Draw a card, then discard a card.",
    )],
    ..oracle::UNFULFILLED_DESIRES
};
