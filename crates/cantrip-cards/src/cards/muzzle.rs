use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt by enchanted creature" (CR 615.1): any damage the creature this aura enchants deals.
fn dealt_by_enchanted_creature(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    q.attached_to(asker.source) == Some(d.source)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage dealt by enchanted creature",
        applies: dealt_by_enchanted_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    enchant: Some(targets::CREATURE),
    ..oracle::MUZZLE
};
