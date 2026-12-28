use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Discard a creature card: Draw a card." (CR 602.2b, 701.9a): the tap and the discard are the cost; the card discarded is
/// a creature card from the controller's hand.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(discard(1, targets::filters::creature)),
        |g, item| effects::draw(g, item, 1),
        "{T}, Discard a creature card: Draw a card.",
    )],
    ..oracle::SELHOFF_ENTOMBER
};
