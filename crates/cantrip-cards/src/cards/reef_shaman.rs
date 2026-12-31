use cantrip_api::*;
use cantrip_mechanics::{lands::BASIC_LAND_TYPES, targets, text_change};
use cantrip_oracle as oracle;

/// "Target land becomes the basic land type of your choice until end of turn." (CR 305.7, 608.2d): the type is chosen as this
/// resolves and replaces the land's other land types and the abilities of its rules text.
fn becomes_the_chosen_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = text_change::one_subtype(g, item.controller, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::Chosen)?;
    g.add_effect(item.object, land, EffectKind::SetLandType(chosen), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, becomes_the_chosen_type, "{T}: Target land becomes the basic land type of your choice until end of turn.")
        .targets(&[targets::LAND])],
    ..oracle::REEF_SHAMAN
};
