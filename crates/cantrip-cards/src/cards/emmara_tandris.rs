use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to creature tokens you control" (CR 615.1): a creature token its controller
/// controls, judged as the damage is dealt.
fn creature_token_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Object(id) if q.state().obj(id).token && q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to creature tokens you control",
        applies: creature_token_you_control,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::EMMARA_TANDRIS
};
