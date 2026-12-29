use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage of any kind dealt to a creature on the battlefield, whoever controls it (CR 615.1, 120.3).
fn dealt_to_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

const DAMAGE_TO_CREATURES: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage dealt to creatures",
    damage: "damage",
    of_it: None,
    applies: dealt_to_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that would be dealt to creatures this turn.",
};

/// "Prevent all damage that would be dealt to creatures this turn" (CR 615.1, 611.2a): until end of turn, to any creature.
fn prevent_damage_to_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_to_creatures),
    granted_preventions: &[DAMAGE_TO_CREATURES],
    ..oracle::FORFEND
};
