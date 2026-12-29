use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target permanent becomes an artifact in addition to its other types." (CR 205.1b, 611.2a, 613.1d), with no end.
fn becomes_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, permanent, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}{U}"), becomes_an_artifact, "{1}{U}{U}: Target permanent becomes an artifact in addition to its other types.")
            .targets(&[targets::PERMANENT]),
        ability(cost("{3}{U}"), effects::gain_control_of_target, "{3}{U}: Gain control of target artifact.").targets(&[targets::ARTIFACT]),
    ],
    ..oracle::MEMNARCH
};
