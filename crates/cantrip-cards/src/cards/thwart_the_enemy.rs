use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage from a creature the spell's controller's opponents control (CR 615.1, 109.2): read as the damage would be dealt.
fn from_opponents_creature(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    prevention::damage_by_a_creature(q, d) && q.controller(d.source) != asker.controller
}

const DAMAGE_FROM_OPPONENTS_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage dealt by creatures your opponents control",
    damage: "damage",
    of_it: None,
    applies: from_opponents_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt this turn by creatures your opponents control.",
};

fn prevent_damage_from_opponents_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_from_opponents_creatures),
    granted_preventions: &[DAMAGE_FROM_OPPONENTS_CREATURES],
    ..oracle::THWART_THE_ENEMY
};
