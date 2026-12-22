use cantrip_api::*;
use cantrip_mechanics::retrace;
use cantrip_oracle as oracle;

/// "Merfolk and Druid cards in your graveyard have retrace" (CR 702.81a): the permission reaches each card in its
/// controller's graveyard whose characteristics, as layers are applied so far, have the Merfolk or Druid type (CR 205.3m,
/// kindred included), and the controller is the one whose graveyard it is (CR 404.1, 613.1). Both types are read through the Historian's words (CR 612.2).
fn merfolk_or_druid_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let controller = q.state().obj(source).controller;
    let words = q.words(source);
    q.state().obj(affected).zone == Zone::graveyard(controller)
        && (so_far.has_subtype(words.subtype(Subtype::Merfolk)) || so_far.has_subtype(words.subtype(Subtype::Druid)))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        merfolk_or_druid_card_in_your_graveyard,
        retrace::give,
        "Merfolk and Druid cards in your graveyard have retrace.",
    )
    .everywhere()],
    ..oracle::DEEPROOT_HISTORIAN
};
