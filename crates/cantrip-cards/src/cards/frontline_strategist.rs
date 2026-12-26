use cantrip_api::*;
use cantrip_mechanics::{morph, prevention, triggers};
use cantrip_oracle as oracle;

/// "Combat damage non-Soldier creatures would deal" (CR 615.1, 510.2): judged of the source as the damage would be dealt, as it last was if
/// it is gone, the creature type read through the card's own text (CR 612).
fn combat_damage_by_a_non_soldier_creature(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.combat && prevention::damage_by_a_creature(q, d) && !q.chars(d.source).has_subtype(q.words(asker.source).subtype(Subtype::Soldier))
}

const COMBAT_DAMAGE_BY_NON_SOLDIERS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all combat damage non-Soldier creatures would deal",
    damage: "combat damage",
    of_it: None,
    applies: combat_damage_by_a_non_soldier_creature,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "prevent all combat damage non-Soldier creatures would deal this turn.",
};

fn prevent_it_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{W}")), "Morph {W}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, prevent_it_this_turn, "When this creature is turned face up, prevent all combat damage non-Soldier creatures would deal this turn.")],
    granted_preventions: &[COMBAT_DAMAGE_BY_NON_SOLDIERS],
    ..oracle::FRONTLINE_STRATEGIST
};
