use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Discard a creature card": a creature card in the activator's hand.
fn creature_card(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    q.chars(card).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{G}").and(discard(1, creature_card)), library::search_for_a_creature_card_to_hand, "{G}, Discard a creature card: Search your library for a creature card, reveal that card, put it into your hand, then shuffle.")],
    ..oracle::SURVIVAL_OF_THE_FITTEST
};
