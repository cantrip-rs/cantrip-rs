use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage from a creature source (CR 615.1, 109.2): "prevent all damage that would be dealt by creatures this turn".
fn dealt_by_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    prevention::damage_by_a_creature(q, d)
}

const DAMAGE_BY_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage dealt by creatures",
    damage: "damage",
    of_it: None,
    applies: dealt_by_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt by creatures this turn.",
};

/// Until end of turn, to anyone (CR 615.1, 611.2a).
fn prevent_damage_by_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_by_creatures),
    granted_preventions: &[DAMAGE_BY_CREATURES],
    ..oracle::ETHEREAL_HAZE
};
