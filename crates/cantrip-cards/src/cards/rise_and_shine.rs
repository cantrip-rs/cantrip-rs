use cantrip_api::*;
use cantrip_mechanics::{animate, effects, overload, targets, Animation};
use cantrip_oracle as oracle;

/// "Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters on each artifact that became a
/// creature this way." Overloaded (CR 702.96a), each noncreature artifact you control does. It is for good (CR 611.2a), it keeps its
/// other types and subtypes (CR 205.1b), and it gets the counters before state-based actions look at a 0/0 (CR 704.4).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let artifacts = overload::affected(g, item, |chars, controller| {
        chars.is(CardType::Artifact) && !chars.is(CardType::Creature) && controller == you
    });
    instruction(g, |g| {
        for &artifact in &artifacts {
            animate(g, item.object, artifact, &Animation {
                power: 0,
                toughness: 0,
                colors: None,
                types: TypeSet::of(&[CardType::Artifact]),
                subtypes: &[],
                all_creature_types: false,
                replaces_creature_types: false,
                keywords: Keywords::NONE,
                ability: None,
            }, Duration::Indefinite);
        }
    });
    g.end_sentence();
    effects::counters_on_each(g, &artifacts, CounterKind::PlusOne, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::noncreature_artifact_you_control)], effect),
    overload: Some(mana("{4}{U}{U}")),
    ..oracle::RISE_AND_SHINE
};
