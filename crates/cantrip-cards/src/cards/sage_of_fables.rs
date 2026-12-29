use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets};
use cantrip_oracle as oracle;

/// "Each other Wizard creature you control enters with an additional +1/+1 counter on it" (CR 614.1c, 614.12, 122.6): another
/// permanent about to enter under this one's controller that would be a Wizard creature there. One entering together with this
/// sees no Sage yet (the ruling).
fn another_wizard_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let wizard = q.words(asker.source).subtype(Subtype::Wizard);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature)
            && q.chars(z.object).has_subtype(wizard))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_wizard_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    abilities: &[ability(
        // Only +1/+1 counters pay it, from any creature you control (CR 118.3, 122.1).
        cost("{2}").and(remove_kind_counters_among(CounterKind::PlusOne, 1, targets::filters::creature)),
        |g, item| effects::draw(g, item, 1),
        "{2}, Remove a +1/+1 counter from a creature you control: Draw a card.",
    )],
    ..oracle::SAGE_OF_FABLES
};
