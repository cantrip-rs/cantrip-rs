use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target land becomes an artifact in addition to its other types until end of turn." (CR 205.1b, 613.1d, 611.2a): the
/// artifact type is added in layer 4, keeping every type and subtype it had, for the rest of the turn.
fn becomes_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, land, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, becomes_an_artifact, "{T}: Target land becomes an artifact in addition to its other types until end of turn.")
        .targets(&[targets::LAND])],
    ..oracle::MYR_LANDSHAPER
};
