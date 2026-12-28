use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target artifact or land. If an artifact is destroyed this way, create a Treasure token" (CR 701.8, 608.2h): the target's
/// artifact-ness is read as it is destroyed, and the Treasure comes only if it really left the battlefield (not indestructible or
/// regenerated). A land is destroyed without a Treasure.
fn destroy_an_artifact_or_land_and_make_a_treasure_if_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let artifact = g.chars(permanent).is(CardType::Artifact);
    if !g.destroy_all(&[permanent]).is_empty() && artifact {
        tokens::create_a_treasure(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_LAND], destroy_an_artifact_or_land_and_make_a_treasure_if_artifact),
    ..oracle::SMASHING_SUCCESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
