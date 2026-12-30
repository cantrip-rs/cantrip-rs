use cantrip_api::*;
use cantrip_mechanics::{attach, coven, statics, targets};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt by enchanted creature" (CR 615.1, 303.4m), whatever it would be dealt to.
fn combat_damage_by_enchanted_creature(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    damage.combat && q.attached_to(asker.source) == Some(damage.source)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_defender, "Enchanted creature has defender.")],
    preventions: &[PreventionDef {
        hint: "prevents all combat damage that would be dealt by enchanted creature",
        applies: combat_damage_by_enchanted_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    // The creature this Aura was attached to as it was sacrificed to pay the cost (CR 608.2h).
    abilities: &[ability(
        cost("{2}{W}").and(SACRIFICE_THIS),
        attach::exile_enchanted_creature,
        "Coven — {2}{W}, Sacrifice this Aura: Exile enchanted creature. Activate only if you control three or more creatures with different powers.",
    )
    .condition(coven::you_control_asked)],
    ..oracle::CANDLETRAP
};
