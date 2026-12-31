use cantrip_api::*;
use cantrip_mechanics::{effects, lands::BASIC_LAND_TYPES, targets, text_change, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Until end of turn, target land you control becomes the basic land type of your choice in addition to its other types."
/// (CR 205.1b, 305.6, 305.7, 608.2d): the type is chosen as this resolves; the land keeps its types and abilities and has the
/// mana ability of the type besides (the ruling).
fn becomes_the_chosen_land_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = text_change::one_subtype(g, item.controller, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::Chosen)?;
    g.add_effect(item.object, land, EffectKind::AddSubtype(chosen), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::gain_three_life, "When this artifact enters, you gain 3 life."),
        ability(TAP, becomes_the_chosen_land_type, "{T}: Until end of turn, target land you control becomes the basic land type of your choice in addition to its other types.")
            .targets(&[targets::LAND_YOU_CONTROL]),
    ],
    ..oracle::NAVIGATORS_COMPASS
};
