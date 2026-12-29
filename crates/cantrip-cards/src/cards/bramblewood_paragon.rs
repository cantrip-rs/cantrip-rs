use cantrip_api::*;
use cantrip_mechanics::{replacements, statics};
use cantrip_oracle as oracle;

/// "Each other Warrior creature you control enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12, 122.6): another
/// permanent about to enter under this one's controller that would be a Warrior creature there. One entering together with this
/// sees no Paragon yet (the ruling).
fn another_warrior_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let warrior = q.words(asker.source).subtype(Subtype::Warrior);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && q.chars(z.object).has_subtype(warrior))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_warrior_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures_with_plus_one_counters,
        statics::have_trample,
        "Each creature you control with a +1/+1 counter on it has trample.",
    )],
    ..oracle::BRAMBLEWOOD_PARAGON
};
