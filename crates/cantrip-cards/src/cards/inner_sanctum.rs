use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment};
use cantrip_oracle as oracle;

/// "Damage that would be dealt to creatures you control" (CR 615.1): to a creature on the battlefield its controller controls.
fn to_a_creature_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[cumulative_upkeep!(
            Payment::Life(2),
            "Cumulative upkeep—Pay 2 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        )],
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to creatures you control",
        applies: to_a_creature_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::INNER_SANCTUM
};
