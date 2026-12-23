use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), |g, item| effects::draw(g, item, 1), "{2}, {T}: Draw a card. Activate only if you have no cards in hand.").condition(you_have_no_cards_in_hand)],
    ..oracle::FOOLS_TOME
};
