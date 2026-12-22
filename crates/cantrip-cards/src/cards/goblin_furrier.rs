use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that this creature would deal to snow creatures" (CR 615.1, 604.1, 205.4g): damage from this creature, combat
/// or not, to a creature that is snow as it would be dealt.
fn by_this_to_a_snow_creature(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    damage.source == asker.source
        && matches!(damage.target, Target::Object(id) if q.chars(id).is(CardType::Creature) && q.chars(id).supertypes.snow)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that Goblin Furrier would deal to snow creatures",
        applies: by_this_to_a_snow_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::GOBLIN_FURRIER
};
