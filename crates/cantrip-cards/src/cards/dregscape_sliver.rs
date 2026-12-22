use cantrip_api::*;
use cantrip_mechanics::{lands, statics, unearth};
use cantrip_oracle as oracle;

/// "Each Sliver creature card in your graveyard" (CR 404.2, 109.2a): a card that is both a creature and a Sliver, in the graveyard of this
/// permanent's controller.
fn sliver_creature_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.state().obj(source).controller)
        && statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>(q, source, affected, so_far)
}

/// "Each Sliver creature card in your graveyard has unearth {2}." (CR 113.6, while this is on the battlefield) and its own Unearth {2}
/// (CR 702.84). The exile at the next end step is `delayed` ability 0 for both.
pub static CARD: CardDef = CardDef {
    abilities: &[unearth::ability(mana("{2}"), "Unearth {2}")],
    delayed: &[unearth::EXILE, unearth::ability(mana("{2}"), "Unearth {2}")],
    statics: &[static_ability(
        Layer::Ability,
        sliver_creature_card_in_your_graveyard,
        statics::has_delayed_ability::<1>,
        "Each Sliver creature card in your graveyard has unearth {2}.",
    )
    .everywhere()],
    ..oracle::DREGSCAPE_SLIVER
};
