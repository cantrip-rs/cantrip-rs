use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target nonland permanent becomes an artifact in addition to its other types until end of turn." (CR 205.1b, 613.1d,
/// 611.2a): the artifact type is added in layer 4, keeping every type and subtype it had, for the rest of the turn.
/// Nothing happens if it is no longer a legal target (CR 608.2b).
fn becomes_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(TAP, becomes_an_artifact, "{T}: Target nonland permanent becomes an artifact in addition to its other types until end of turn.")
            .targets(&[targets::NONLAND_PERMANENT]),
    ],
    ..oracle::LIQUIMETAL_TORQUE
};
