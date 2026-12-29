use cantrip_api::*;
use cantrip_mechanics::{counters, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target noncreature artifact you control becomes an artifact creature and gains flying. If it's not a
/// Vehicle, it has base power and toughness 1/1 until end of turn." (CR 205.1b, 301.7a, 613.1d, 613.4b): it keeps all its
/// types and gains the creature type; a Vehicle keeps its printed power and toughness.
fn animate_with_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        let types = TypeSet::of(&[CardType::Artifact, CardType::Creature]);
        g.add_effect(item.object, artifact, EffectKind::AddTypes(types), Duration::EndOfTurn);
        g.add_effect(item.object, artifact, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
    });
    g.end_sentence();
    if !g.chars(artifact).has_subtype(Subtype::Vehicle) {
        g.add_effect(item.object, artifact, EffectKind::SetPt(1, 1), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{U}"),
            animate_with_flying,
            "{2}{U}: Until end of turn, target noncreature artifact you control becomes an artifact creature and gains flying. If it's not a Vehicle, it has base power and toughness 1/1 until end of turn.",
        )
        .targets(&[target(targets::noncreature_artifact_you_control)]),
        triggered(
            triggers::YOUR_UPKEEP,
            counters::one_on_each_target::<{ CounterKind::PlusOne as usize }>,
            "At the beginning of your upkeep, put a +1/+1 counter on each of up to three target noncreature artifacts.",
        )
        .targets(&[targets::NONCREATURE_ARTIFACT.between(0, 3)]),
    ],
    ..oracle::KATSUMASA_THE_ANIMATOR
};
