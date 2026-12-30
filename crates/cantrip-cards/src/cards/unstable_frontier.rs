use cantrip_api::*;
use cantrip_mechanics::lands::BASIC_LAND_TYPES;
use cantrip_mechanics::{targets, text_change};
use cantrip_oracle as oracle;

/// "Target land you control becomes the basic land type of your choice until end of turn" (CR 205.3i, 305.7): the chosen type is set
/// as the ability resolves and replaces the land's land types and the abilities they gave it (CR 305.7). With the target gone nothing
/// is chosen (CR 608.2b).
fn becomes_a_basic_land_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let basic = text_change::one_subtype(g, item.controller, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::Chosen)?;
    instruction(g, |g| g.add_effect(item.object, land, EffectKind::SetLandType(basic), Duration::EndOfTurn));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, becomes_a_basic_land_type, "{T}: Target land you control becomes the basic land type of your choice until end of turn.")
            .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::UNSTABLE_FRONTIER
};
