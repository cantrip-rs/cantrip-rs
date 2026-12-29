use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "If a source would deal 3 or less damage to this creature, prevent that damage" (CR 615.1).
fn three_or_less_to_this(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.amount <= 3 && prevention::damage_to_this(q, asker, d)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents damage of 3 or less dealt to it",
        applies: three_or_less_to_this,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::CALLOUS_GIANT
};
