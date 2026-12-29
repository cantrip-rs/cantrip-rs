use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The mana from artifact sources spent to cast `spell`. A creature put onto the battlefield without being cast, or a copy, had
/// none spent (CR 707.10).
fn mana_from_artifacts(q: &dyn Query, spell: ObjectId) -> u32 {
    q.history().mana_from_spent_to_cast(spell, SourceKind::ArtifactSource)
}

/// "Each creature you control enters" (CR 614.1c, 614.12): a creature as it would exist on the battlefield, entering under your
/// control.
fn a_creature_of_yours_cast_with_artifact_mana_enters(q: &dyn Query, asker: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Battlefield)
        && z.controller == asker.controller
        && q.chars(z.object).is(CardType::Creature)
        && mana_from_artifacts(q, z.object) > 0)
}

/// "... with an additional +1/+1 counter on it for each mana from an artifact source spent to cast it" (CR 122.6).
fn a_counter_for_each_such_mana(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        z.counters[CounterKind::PlusOne as usize] += mana_from_artifacts(q, z.object) as i32;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, tokens::create_a_treasure, "{T}: Create a Treasure token.")],
    mana_told_apart: ManaAsked::from(SourceKind::ArtifactSource),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        a_creature_of_yours_cast_with_artifact_mana_enters,
        a_counter_for_each_such_mana,
        "enters with an additional +1/+1 counter for each mana from an artifact source spent to cast it",
    )],
    ..oracle::COIN_OF_MASTERY
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
