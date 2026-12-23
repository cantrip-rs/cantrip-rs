use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to and dealt by creatures you control." (CR 615.1, 120.2): combat damage
/// whose target or whose source is a creature on the battlefield you control. Damage to or from a noncreature permanent, and
/// noncombat damage, is not named.
fn combat_damage_to_or_by_creature_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    let creature = |id: ObjectId| q.is_on_battlefield(id) && statics::creature_you_control(q, asker, id);
    d.combat && (matches!(d.target, Target::Object(id) if creature(id)) || creature(d.source))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all combat damage that would be dealt to and dealt by creatures you control",
        applies: combat_damage_to_or_by_creature_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::STATECRAFT
};
