use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to creatures" (CR 615.1): damage of any kind to a creature on the battlefield.
fn damage_to_a_creature(q: &dyn Query, _: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage dealt to creatures",
        applies: damage_to_a_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::BUBBLE_MATRIX
};
