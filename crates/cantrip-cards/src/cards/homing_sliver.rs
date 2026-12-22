use cantrip_api::*;
use cantrip_mechanics::{lands, statics, typecycling};
use cantrip_oracle as oracle;

/// "Each Sliver card in each player's hand" (CR 402.1, 108.2): a card in any hand that is a Sliver, creature card or not.
fn sliver_card_in_a_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone.is(ZoneKind::Hand) && statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>(q, source, affected, so_far)
}

/// "Each Sliver card in each player's hand has slivercycling {3}." (CR 113.6, while this is on the battlefield) and its own Slivercycling
/// {3} (CR 702.29e). The card is discarded and the library searched by the player whose hand it is in.
pub static CARD: CardDef = CardDef {
    abilities: &[typecycling::ability(
        Subtype::Sliver,
        mana("{3}"),
        "Slivercycling {3} ({3}, Discard this card: Search your library for a Sliver card, reveal it, put it into your hand, then shuffle.)",
    )],
    delayed: &[typecycling::ability(Subtype::Sliver, mana("{3}"), "Slivercycling {3}")],
    statics: &[static_ability(
        Layer::Ability,
        sliver_card_in_a_hand,
        statics::grant_delayed_ability,
        "Each Sliver card in each player's hand has slivercycling {3}.",
    )
    .everywhere()],
    ..oracle::HOMING_SLIVER
};
