use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "... by creatures with first strike" (CR 615.1, 609.7c): a creature with first strike, wherever it is, as it is when the damage is
/// dealt. Double strike is another keyword ability (CR 702.4), not first strike.
fn by_a_creature_with_first_strike(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    prevention::damage_to_this_by_a_creature(q, asker, d) && q.chars(d.source).has(Keyword::FirstStrike)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to this creature by creatures with first strike",
        applies: by_a_creature_with_first_strike,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::TRESSERHORN_SKYKNIGHT
};
