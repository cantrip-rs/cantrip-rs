use cantrip_api::*;
use cantrip_mechanics::{Animation, targets};
use cantrip_oracle as oracle;

/// "Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters on it." It is an artifact
/// already and keeps all it is (CR 205.1b): Creature is added to its types (layer 4) and its base power and toughness are set to
/// 0/0 (layer 7b). The change has no duration, so it lasts (CR 611.2a, `Duration::Indefinite`). No player gets priority between the
/// two sentences, so the 0/0 has its counters before it could die (CR 704.3, 704.5f). The target was judged before it became a
/// creature: it is the same object that gets the counters.
/// A target that has left the battlefield, or is illegal, is not affected (CR 608.2b, 400.7).
fn becomes_a_0_0_artifact_creature_with_four_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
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
    g.add_counters(artifact, CounterKind::PlusOne, 4);
    Ok(())
}

/// The Adventure half, a sorcery (CR 716.3b): its one target is a noncreature artifact you control (CR 115.1).
pub static BRING_TO_LIFE: CardDef = CardDef {
    spell: spell(&[target(targets::noncreature_artifact_you_control)], becomes_a_0_0_artifact_creature_with_four_counters),
    ..oracle::BRING_TO_LIFE
};

/// The creature half: a 2/2 Faerie with flying (CR 702.9). Its Adventure is `BRING_TO_LIFE`; the creature can be cast from hand
/// or, after the Adventure resolves, from exile (CR 716.3d).
pub static CARD: CardDef = CardDef { adventure: Some(&BRING_TO_LIFE), ..oracle::ANIMATING_FAERIE };

pub static EXTRA: &[&CardDef] = &[&BRING_TO_LIFE];
