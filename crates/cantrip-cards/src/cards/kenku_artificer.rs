use cantrip_api::*;
use cantrip_mechanics::{Animation, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put three +1/+1 counters on up to one target noncreature artifact. That artifact becomes a 0/0 Homunculus artifact creature
/// with flying." A "[creature type] artifact creature" keeps its card types and its subtypes other than creature types, which
/// Homunculus replaces (CR 205.1b: a Kindred artifact loses its Rogue); it gains Creature and flying, its base power and
/// toughness are 0/0 (CR 613.4b), for as long as it is that object. An attached Equipment that becomes a creature is
/// unattached by the state-based actions (CR 301.5c, 704.5p). With no legal target there is nothing to do.
fn homunculus_servant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(artifact, CounterKind::PlusOne, 3);
    g.end_sentence();
    let subtypes = [g.words(item.object).subtype(Subtype::Homunculus)];
    let animation = Animation {
        power: 0,
        toughness: 0,
        colors: None,
        types: TypeSet::of(&[CardType::Artifact]),
        subtypes: &subtypes,
        all_creature_types: false,
        replaces_creature_types: true,
        keywords: Keywords::of(&[Keyword::Flying]),
        ability: None,
    };
    cantrip_mechanics::animate(g, item.object, artifact, &animation, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        homunculus_servant,
        "Homunculus Servant \u{2014} When this creature enters, put three +1/+1 counters on up to one target noncreature artifact. That artifact becomes a 0/0 Homunculus artifact creature with flying.",
    )
    .targets(&[targets::NONCREATURE_ARTIFACT.optional()])],
    ..oracle::KENKU_ARTIFICER
};
