use cantrip_api::*;
use cantrip_mechanics::{choose_color, effects, targets};
use cantrip_oracle as oracle;

const ASK: Question =
    Question::new("ProtectFromArtifacts", "protection from artifacts?", "If you don't, you choose a color instead", "From artifacts", "Choose a color");

/// "Target artifact or creature you control gains protection from artifacts or from the color of your choice until end of turn."
/// (CR 702.16a, 611.2a, 608.2d): which is chosen as the spell resolves (the ruling), a yes/no for artifacts and on no a color.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let kind = if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        EffectKind::ProtectionFromTypes(TypeSet::of(&[CardType::Artifact]))
    } else {
        EffectKind::Protection(ColorSet::of(choose_color(g, item.controller, item.object)?))
    };
    g.add_effect(item.object, permanent, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_CREATURE_YOU_CONTROL], effect),
    ..oracle::APOSTLES_BLESSING
};
