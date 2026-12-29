use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "Each other non-Human creature you control enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12, 122.6): another
/// permanent about to enter under this one's controller that would be a creature and not a Human there (the rulings: judged as it
/// would exist, so a copy's Human is read). Those entering together with this see no Grumgully yet.
fn another_non_human_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let human = q.words(asker.source).subtype(Subtype::Human);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && !q.chars(z.object).has_subtype(human))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_non_human_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    ..oracle::GRUMGULLY_THE_GENEROUS
};
