use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "Each creature card in your hand has cycling {1}{U}." (CR 702.29a, 613.1f): a creature card in the hand of the player who
/// controls the Mystic gets the granted cycling ability, beside any cycling of its own.
fn creature_card_in_your_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::hand(q.controller(source)) && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::cycling(mana("{1}{U}"), "Cycling {1}{U}")],
    statics: &[static_ability(
        Layer::Ability,
        creature_card_in_your_hand,
        statics::grant_delayed_ability,
        "Each creature card in your hand has cycling {1}{U}.",
    )
    .everywhere()],
    ..oracle::RHET_TOMB_MYSTIC
};
