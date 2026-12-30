use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Combat damage from an attacking creature (CR 615.1, 508.1): whether it is attacking as the damage would be dealt.
fn combat_from_attacking_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && q.is_attacking(d.source)
}

const COMBAT_FROM_ATTACKING_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents combat damage from attacking creatures",
    damage: "combat damage",
    of_it: None,
    applies: combat_from_attacking_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt this turn by attacking creatures.",
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[COMBAT_FROM_ATTACKING_CREATURES],
    ..oracle::HARMLESS_ASSAULT
};
