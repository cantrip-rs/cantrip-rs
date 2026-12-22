use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to this creature by creatures." (CR 615.1): a static ability's prevention applies
/// to a creature source wherever it is - a permanent, or a creature card or spell off the battlefield (CR 609.7c), not
/// `prevention::damage_by_a_creature`, which is a resolved effect's (CR 109.2).
fn damage_by_a_creature_to_this(q: &dyn Query, asker: &Asker, e: &DamageEvent) -> bool {
    q.chars(e.source).is(CardType::Creature)
        && matches!(e.target, Target::Object(o) if o == asker.source)
}

pub static CARD: CardDef = CardDef {
    preventions: &[
        PreventionDef {
            hint: "prevents all damage that would be dealt to this creature by creatures",
            applies: damage_by_a_creature_to_this,
            amount: PreventionAmount::All,
            then: None,
        },
    ],
    ..oracle::CHAMPION_LANCER
};
