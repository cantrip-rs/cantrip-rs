use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, same_name, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonland permanent if another permanent with the same name is on the battlefield. Draw a card." (CR 201.2,
/// 608.2c): the other permanent is looked for as the spell resolves; with the target gone the spell does nothing, so no card is drawn.
fn destroy_if_a_namesake_is_out_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let namesake = g.state().battlefield().iter().any(|&id| id != permanent && same_name(g, id, permanent));
    if namesake {
        destroy_target(g, item, 0);
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], destroy_if_a_namesake_is_out_then_draw),
    ..oracle::WINNOW
};
