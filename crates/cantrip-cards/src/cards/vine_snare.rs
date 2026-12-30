use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Combat damage from a creature with power 4 or less (CR 615.1, 510.2): its power as the damage would be dealt.
fn combat_from_small_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && q.chars(d.source).power.is_some_and(|power| power <= 4)
}

const COMBAT_FROM_POWER_4_OR_LESS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents combat damage from creatures with power 4 or less",
    damage: "combat damage",
    of_it: None,
    applies: combat_from_small_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt this turn by creatures with power 4 or less.",
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[COMBAT_FROM_POWER_4_OR_LESS],
    ..oracle::VINE_SNARE
};
