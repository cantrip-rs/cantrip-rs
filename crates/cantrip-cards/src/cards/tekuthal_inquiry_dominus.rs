use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If you would proliferate" (CR 701.34a, 614.1a): a proliferate by Tekuthal's controller, whatever spell or ability makes
/// it. An opponent's proliferate is not "you".
fn you_would_proliferate(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Proliferate(p) if p.player == asker.controller)
}

/// "... proliferate twice instead" (CR 614.1a, 614.6): the proliferate does not happen; the two made in its place are the
/// effect's `proliferates`, each a whole proliferate with its own choice, which another such effect may still apply to
/// (CR 614.5).
fn instead_of_proliferating(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Proliferate(p) = proposal {
        p.replaced = true;
    }
}

/// "Other artifacts, creatures, and planeswalkers you control" (CR 118.3, 122.1): an artifact, creature or planeswalker other
/// than Tekuthal itself. "You control" is the cost's own (`remove_counters_among`).
fn other_artifact_creature_or_planeswalker(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    id != asker.source && (c.is(CardType::Artifact) || c.is(CardType::Creature) || c.is(CardType::Planeswalker))
}

/// "Put an indestructible counter on Tekuthal." (CR 122.1b): nothing once it has left the battlefield (CR 400.7).
fn indestructible_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Indestructible, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U/P}{U/P}").and(remove_counters_among(3, other_artifact_creature_or_planeswalker)),
        indestructible_counter,
        "{1}{U/P}{U/P}, Remove three counters from among other artifacts, creatures, and planeswalkers you control: Put an indestructible counter on Tekuthal. ({U/P} can be paid with either {U} or 2 life.)",
    )],
    replacements: &[replacement(ReplacementKind::Proliferate, you_would_proliferate, instead_of_proliferating, "proliferates twice instead")
        .proliferates(2)],
    ..oracle::TEKUTHAL_INQUIRY_DOMINUS
};
