use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage of any kind to creatures the spell's controller controls (CR 615.1, 120.1).
fn dealt_to_your_creature(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    prevention::damage_to_creatures_you_control(q, asker, d)
}

const DAMAGE_TO_YOUR_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage dealt to creatures you control",
    damage: "damage",
    of_it: None,
    applies: dealt_to_your_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt this turn to creatures you control.",
};

fn prevent_damage_to_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_to_your_creatures),
    granted_preventions: &[DAMAGE_TO_YOUR_CREATURES],
    ..oracle::DIVINE_LIGHT
};
