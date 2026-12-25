use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to this creature by creatures blocking it" (CR 615.1, 509.1h): combat damage
/// to Armored Transport whose source is a creature blocking it, the blocker's own blocks as they stand.
fn combat_damage_from_a_blocker(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.combat && matches!(d.target, Target::Object(id) if id == asker.source) && q.creatures_blocked_by(d.source).contains(&asker.source)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all combat damage that would be dealt to this creature by creatures blocking it",
        applies: combat_damage_from_a_blocker,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::ARMORED_TRANSPORT
};
