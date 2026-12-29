use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to attacking creatures you control" (CR 615.1, 510.2).
fn combat_damage_to_your_attacker(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.combat && matches!(d.target, Target::Object(id) if prevention::attacking_creature_you_control(q, asker, id))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents combat damage dealt to your attacking creatures",
        applies: combat_damage_to_your_attacker,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::DOLMEN_GATE
};
