use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// A card that is not a creature card, as the discard "a noncreature card" asks for.
fn noncreature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    !q.chars(id).is(CardType::Creature)
}

/// "When this creature enters, sacrifice it unless you discard a noncreature card." (CR 608.2c, 118.12, 701.21a): the
/// controller pays by discarding a noncreature card, or the creature is sacrificed (`effects::sacrifice_this_unless_pay`).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, discard(1, noncreature)),
        "When this creature enters, sacrifice it unless you discard a noncreature card.",
    )],
    ..oracle::DREKAVAC
};
