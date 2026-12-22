use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Cards in graveyards": every player's. A card's owner is no matter to it.
fn in_a_graveyard(view: &dyn LayerQuery, _: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(affected).zone.is(ZoneKind::Graveyard)
}

pub static CARD: CardDef = CardDef {
    // A static ability in layer 6 (CR 613.1f) that reaches outside the battlefield. A card put onto the battlefield from a
    // graveyard has its "enters with" abilities there, and an ability that triggers on leaving the battlefield looks back to
    // it (the rulings), so neither is lost.
    statics: &[loses_all_abilities(in_a_graveyard, "Cards in graveyards lose all abilities.").everywhere()],
    ..oracle::YIXLID_JAILER
};
