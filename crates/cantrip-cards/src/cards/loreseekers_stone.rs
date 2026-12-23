use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects};
use cantrip_oracle as oracle;

/// "This ability costs {1} more to activate for each card in your hand." (CR 601.2f, 602.2b): generic mana, read as the
/// ability is activated, of its controller's hand.
fn more_per_card_in_hand(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::more(cards_in_hand(q, asker.controller) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}, {T}"), |g, item| effects::draw(g, item, 3), "{3}, {T}: Draw three cards. This ability costs {1} more to activate for each card in your hand.")
        .cost_change(more_per_card_in_hand)],
    ..oracle::LORESEEKERS_STONE
};
