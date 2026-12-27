use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "There are five or more cards in your graveyard" (CR 400.1): the cards in the graveyard of the creature's controller, as
/// attackers are declared (CR 508.1c). Asked of this creature only.
fn attacks_only_with_five_cards_in_your_graveyard(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || q.state().graveyard_cards(q.controller(attacker)).count() >= 5
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attacks_only_with_five_cards_in_your_graveyard],
    abilities: &[triggers::cycling(mana("{U}"), "Cycling {U} ({U}, Discard this card: Draw a card.)")],
    ..oracle::RIVER_SERPENT
};
