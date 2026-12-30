use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, lands, targets};
use cantrip_oracle as oracle;

/// Whether a land has a nonbasic land type (CR 205.3i): Cave, Desert, Gate, Urza's and the like, which a nonbasic land need not have.
fn has_a_nonbasic_land_type(q: &dyn Query, land: ObjectId) -> bool {
    let chars = q.chars(land);
    chars.subtypes.iter().any(|t| SubtypeSet::LAND_TYPES.has(t) && !lands::BASIC_LAND_TYPES.contains(&t))
}

/// "Draw a card. Then discard a card unless that land had a nonbasic land type." (CR 608.2h): as the land last was on the battlefield
/// (the ruling).
fn draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    let returned = g.cost_objects(item).first().copied();
    if !returned.is_some_and(|land| has_a_nonbasic_land_type(g, land)) {
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(return_to_hand(1, targets::filters::land)),
        draw_then_discard,
        "{T}, Return a land you control to its owner's hand: Draw a card. Then discard a card unless that land had a nonbasic land type.",
    )],
    ..oracle::WONDERSCAPE_SAGE
};
