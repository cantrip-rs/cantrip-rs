use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// Swampwalk is the oracle's keyword; the cycling ability is the cost of paying 2 life and discarding this card (CR 702.29a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling_with_cost(Cost::pay_life(2), "Cycling\u{2014}Pay 2 life. (Pay 2 life, Discard this card: Draw a card.)")],
    ..oracle::STREET_WRAITH
};
