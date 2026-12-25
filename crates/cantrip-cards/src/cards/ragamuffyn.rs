use cantrip_api::*;
use cantrip_mechanics::{effects, you_have_no_cards_in_hand};
use cantrip_oracle as oracle;

/// "Sacrifice a creature or land" (CR 701.21a), Ragamuffyn itself included.
fn creature_or_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Creature) || c.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{T}").and(sacrifice(1, creature_or_land)),
        |g, item| effects::draw(g, item, 1),
        "Hellbent \u{2014} {T}, Sacrifice a creature or land: Draw a card. Activate only if you have no cards in hand.",
    )
    .condition(you_have_no_cards_in_hand)],
    ..oracle::RAGAMUFFYN
};
