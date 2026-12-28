use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{5}, {T}: Draw two cards, then discard a card." (CR 602.2, 121.1, 701.9a, 608.2c): the draw is done before the discard, and the
/// controller chooses the card discarded from the hand that now holds the drawn cards.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}").and(TAP),
        effects::draw_then_discard::<2, 1>,
        "{5}, {T}: Draw two cards, then discard a card.",
    )],
    ..oracle::EMMESSI_TOME
};
