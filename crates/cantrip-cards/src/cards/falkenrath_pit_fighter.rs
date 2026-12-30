use cantrip_api::*;
use cantrip_mechanics::{effects, history::an_opponent_lost_life};
use cantrip_oracle as oracle;

/// "Sacrifice a Vampire" (CR 701.21a, 109.2): any permanent with that subtype, this creature itself among them.
fn a_vampire(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Vampire))
}

/// "{1}{R}, Discard a card, Sacrifice a Vampire: Draw two cards. Activate only if an opponent lost life this turn" (CR 602.5b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(discard_cards(1)).and(sacrifice(1, a_vampire)),
        |g, item| effects::draw(g, item, 2),
        "{1}{R}, Discard a card, Sacrifice a Vampire: Draw two cards. Activate only if an opponent lost life this turn.",
    )
    .condition(an_opponent_lost_life)],
    ..oracle::FALKENRATH_PIT_FIGHTER
};
