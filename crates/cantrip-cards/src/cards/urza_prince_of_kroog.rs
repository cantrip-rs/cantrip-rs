use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_artifact_creatures};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target artifact you control, except it's a 1/1 Soldier creature in addition to its other
/// types." (CR 707.2, 707.9b, 111.1, 612.1): the exception is part of the copy's copiable values, so a copy of the token is a
/// 1/1 Soldier creature too; Soldier is read through this ability's words. Nothing if the target is no longer legal (CR 608.2b).
fn copy_as_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    let soldier = g.words(item.object).subtype(Subtype::Soldier);
    let values = g.copiable_values(artifact).with_type(CardType::Creature).with_subtype(soldier).sized(1, 1);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{6}"),
        copy_as_soldier,
        "{6}: Create a token that's a copy of target artifact you control, except it's a 1/1 Soldier creature in addition to its other types.",
    )
    .targets(&[targets::ARTIFACT_YOU_CONTROL])],
    statics: &[static_ability(Layer::PtModify, your_artifact_creatures, plus_pt::<2, 2>, "Artifact creatures you control get +2/+2.")],
    ..oracle::URZA_PRINCE_OF_KROOG
};
