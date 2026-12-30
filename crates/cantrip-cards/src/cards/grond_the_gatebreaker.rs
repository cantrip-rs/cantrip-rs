use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::statics::artifact_creature_too;
use cantrip_oracle as oracle;

/// "As long as it's your turn and you control an Army, Grond is an artifact creature" (CR 604.2, 613.1d, 205.3m): this Vehicle, on its
/// controller's turn while that player controls a permanent with the Army subtype (any Army, a Vehicle included), read through the
/// words of its text (CR 612.2) as the earlier layers made it.
fn itself_on_your_turn_with_an_army(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    let you = state.obj(source).controller;
    let army = q.words(source).subtype(Subtype::Army);
    source == affected
        && state.turn.active == you
        && state.battlefield().iter().any(|&id| state.obj(id).controller == you && q.chars(id).has_subtype(army))
}

pub static CARD: CardDef = CardDef {
    abilities: &[crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    statics: &[static_ability(
        Layer::Type,
        itself_on_your_turn_with_an_army,
        artifact_creature_too,
        "As long as it's your turn and you control an Army, Grond is an artifact creature.",
    )],
    ..oracle::GROND_THE_GATEBREAKER
};
