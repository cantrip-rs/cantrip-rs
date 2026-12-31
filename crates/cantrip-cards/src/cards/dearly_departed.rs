use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "Each Human creature you control enters" (CR 614.1c, 614.12): a permanent about to enter under the control of this card's owner
/// that would be a Human creature there.
fn a_human_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && q.chars(z.object).has_subtype(q.words(asker.source).subtype(Subtype::Human)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        a_human_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )
    .in_graveyard()],
    ..oracle::DEARLY_DEPARTED
};
