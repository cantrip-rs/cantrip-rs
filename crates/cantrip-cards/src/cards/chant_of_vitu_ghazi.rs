use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Damage that would be dealt by creatures" (CR 615.1, 120.1): from any creature, whatever kind of damage it is (combat or not).
fn from_a_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    prevention::damage_by_a_creature(q, d)
}

/// "Prevent all damage that would be dealt by creatures this turn. You gain life equal to the damage prevented this way." (CR 615.1):
/// the shield the spell puts on the turn, with the life gained as part of each damage event (CR 120.4, as Reverse Damage).
fn prevent_all_damage_by_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_all_damage_by_creatures),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage dealt by creatures",
        applies: from_a_creature,
        gain_prevented: true,
        text: "Prevent all damage that would be dealt by creatures this turn. You gain life equal to the damage prevented this way.",
        ..prevention::ANY_DAMAGE
    }],
    ..oracle::CHANT_OF_VITU_GHAZI
};
