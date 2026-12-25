use cantrip_api::*;
use cantrip_mechanics::{prevention, triggers};
use cantrip_oracle as oracle;

/// Damage of any kind "dealt to artifact creatures" (CR 615.1): what the permanent is, is asked as the damage would be dealt, so one
/// that becomes an artifact creature later this turn is covered.
fn to_an_artifact_creature(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    d.target.object().is_some_and(|id| {
        let c = q.chars(id);
        c.is(CardType::Artifact) && c.is(CardType::Creature)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| {
            prevention::this_turn(g, item, Target::None, 0, Shield::All);
            Ok(())
        },
        "When this creature enters, prevent all damage that would be dealt to artifact creatures this turn.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage to artifact creatures",
        applies: to_an_artifact_creature,
        ..prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt to artifact creatures this turn.")
    }],
    ..oracle::ETHERSWORN_SHIELDMAGE
};
