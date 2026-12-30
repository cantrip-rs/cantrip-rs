use cantrip_api::*;
use cantrip_mechanics::lands::BASIC_LAND_TYPES;
use cantrip_mechanics::{effects, targets, text_change};
use cantrip_oracle as oracle;

/// "Target land becomes the basic land type of your choice until end of turn. Draw a card." (CR 205.3i, 305.7, 611.2c): the
/// chosen basic land type is set as the spell resolves, by its controller, and replaces the land's land types for the turn.
/// With the target gone nothing is chosen and no card is drawn (CR 608.2b).
fn becomes_a_basic_land_type_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let basic = text_change::one_subtype(g, item.controller, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::Chosen)?;
    g.add_effect(item.object, land, EffectKind::SetLandType(basic), Duration::EndOfTurn);
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], becomes_a_basic_land_type_then_draw),
    ..oracle::SHIMMERING_MIRAGE
};
