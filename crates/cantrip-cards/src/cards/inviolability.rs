use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to enchanted creature" (CR 615.1): any damage to the creature this aura enchants.
fn damage_to_enchanted_creature(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(o) if q.attached_to(asker.source) == Some(o))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage dealt to enchanted creature",
        applies: damage_to_enchanted_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    enchant: Some(targets::CREATURE),
    ..oracle::INVIOLABILITY
};
