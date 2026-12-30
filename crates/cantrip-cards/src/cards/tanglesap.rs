use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Combat damage from a creature without trample (CR 615.1, 702.19): read as the damage would be dealt.
fn combat_from_creature_without_trample(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && !q.chars(d.source).keywords.has(Keyword::Trample)
}

const COMBAT_FROM_NON_TRAMPLE: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents combat damage from creatures without trample",
    damage: "combat damage",
    of_it: None,
    applies: combat_from_creature_without_trample,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt this turn by creatures without trample.",
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[COMBAT_FROM_NON_TRAMPLE],
    ..oracle::TANGLESAP
};
