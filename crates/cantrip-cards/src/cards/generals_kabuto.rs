use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::have_shroud;
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to equipped creature." (CR 615.1): combat damage whose target is the creature
/// this Equipment is attached to. Damage the creature deals is not prevented, and neither is noncombat damage.
fn prevent_combat_damage_to_equipped_creature(q: &dyn Query, asker: &Asker, e: &DamageEvent) -> bool {
    let Some(creature) = q.attached_to(asker.source) else { return false };
    e.combat && e.target == Target::Object(creature)
}

/// Equipment. "Equipped creature has shroud" (CR 702.18a) is a Layer::Ability static on the attached creature. The damage
/// prevention is the card's own `PreventionDef` (CR 615.1), applying while it is attached. "Equip {2}" (CR 702.6a) targets any
/// creature you control.
pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[static_ability(Layer::Ability, attached_object, have_shroud, "Equipped creature has shroud.")],
    preventions: &[PreventionDef {
        hint: "prevents all combat damage that would be dealt to equipped creature",
        applies: prevent_combat_damage_to_equipped_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::GENERALS_KABUTO
};
