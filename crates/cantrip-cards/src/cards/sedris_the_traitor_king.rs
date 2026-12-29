use cantrip_api::*;
use cantrip_mechanics::{statics, unearth};
use cantrip_oracle as oracle;

/// "Each creature card in your graveyard" (CR 404.2, 109.2a): a creature card in the graveyard of this permanent's controller.
fn creature_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.state().obj(source).controller) && so_far.is(CardType::Creature)
}

/// "Each creature card in your graveyard has unearth {2}{B}" (CR 113.6, 702.84): the granted unearth is `delayed` ability 1 and the
/// exile at the next end step is ability 0, as on Dregscape Sliver.
pub static CARD: CardDef = CardDef {
    delayed: &[unearth::EXILE, unearth::ability(mana("{2}{B}"), "Unearth {2}{B}")],
    statics: &[static_ability(
        Layer::Ability,
        creature_card_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each creature card in your graveyard has unearth {2}{B}.",
    )
    .everywhere()],
    ..oracle::SEDRIS_THE_TRAITOR_KING
};
