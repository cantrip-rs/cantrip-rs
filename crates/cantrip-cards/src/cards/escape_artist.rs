use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}, Discard a card: Return this creature to its owner's hand." (CR 602.2, 701.9). The discard and the mana are the cost;
/// the creature leaves the battlefield only as the ability resolves. "This creature can't be blocked" is the printed keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}").and(discard_cards(1)), effects::return_this_to_hand, "{U}, Discard a card: Return this creature to its owner's hand.")],
    ..oracle::ESCAPE_ARTIST
};
