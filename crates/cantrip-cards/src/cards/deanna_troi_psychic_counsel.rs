use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "Other creatures you control enter with an additional +1/+1 counter on them." (CR 614.1d, 614.12, 122.6): only a
/// creature entering under this ability's controller, and never Deanna herself, gets the extra counter.
fn other_creatures_enter_with_a_counter(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && z.object != asker.source
            && q.chars(z.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        other_creatures_enter_with_a_counter,
        replacements::enters_with_an_additional_plus_one_counter,
        "enters with an additional +1/+1 counter",
    )],
    ..oracle::DEANNA_TROI_PSYCHIC_COUNSEL
};
