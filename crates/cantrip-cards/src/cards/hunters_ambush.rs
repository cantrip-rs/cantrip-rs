use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Combat damage from a creature that is nongreen as the damage is dealt (CR 615.1, 510.2): the color is read through the spell's words
/// (CR 612).
fn combat_from_nongreen(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && !q.chars(d.source).colors.has(q.words(asker.source).color(Color::Green))
}

const COMBAT_FROM_NONGREEN: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents combat damage from nongreen creatures",
    damage: "combat damage",
    of_it: None,
    applies: combat_from_nongreen,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all combat damage that would be dealt by nongreen creatures this turn.",
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevention::all_combat_damage_listed_first_this_turn),
    granted_preventions: &[COMBAT_FROM_NONGREEN],
    ..oracle::HUNTERS_AMBUSH
};
