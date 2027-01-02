use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{Animation, statics, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

const TEXT: &str = "Artifact creatures you control have flying.";

const ASK: Question = Question::new(
    "BecomeArtifactCreature",
    "have the targeted artifact become a 0/0 artifact creature with four +1/+1 counters on it?",
    "Chosen as the ability resolves",
    "Become a creature",
    "Don't",
);

/// "you may have target noncreature artifact you control become a 0/0 artifact creature" (CR 611.2a, 613.1d, 613.1f): the artifact is
/// already an artifact and keeps its types (CR 205.1b); Creature is added in layer 4 and its base power and toughness are set to 0/0
/// in layer 7b. The change has no duration, so it lasts (`Duration::Indefinite`). The target is chosen as the trigger goes on the
/// stack, and the "may" is asked as it resolves (CR 603.3d). If the artifact is no longer legal the ability does not resolve.
fn becomes_a_0_0_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if !ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    let animation = Animation {
        power: 0,
        toughness: 0,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &[],
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::NONE,
        ability: None,
    };
    cantrip_mechanics::animate(g, item.object, artifact, &animation, Duration::Indefinite);
    g.end_sentence();
    // "If you do, put four +1/+1 counters on it." (CR 608.2c): the counters go on the same object, after it became a creature.
    g.add_counters(artifact, CounterKind::PlusOne, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::your_artifact_creatures, statics::have_flying, TEXT)],
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        becomes_a_0_0_artifact_creature,
        "At the beginning of combat on your turn, you may have target noncreature artifact you control become a 0/0 artifact creature. If you do, put four +1/+1 counters on it.",
    )
    .targets(&[target(targets::noncreature_artifact_you_control)])],
    ..oracle::WORKSHOP_ELDERS
};
