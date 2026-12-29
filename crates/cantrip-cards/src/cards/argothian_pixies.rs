use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by artifact creatures. Prevent all damage that would be dealt to this creature by artifact creatures." (CR 615.1).
fn creature_cant_be_blocked_by_applies(
    q: &dyn Query,
    asker: &Asker,
    e: &DamageEvent,
) -> bool {
    {
        let (source, target) = (e.source, &e.target);
        if !q.state().obj(source).zone.is(ZoneKind::Stack)
            && (q.chars(source).is(CardType::Artifact)
                && q.chars(source).is(CardType::Creature))
            && matches!(* target, Target::Object(o) if asker.source == o)
        {
            return true;
        }
    }
    false
}

pub static CARD: CardDef = CardDef {
    preventions: &[
        PreventionDef {
            hint: "prevents all damage that would be dealt to this creature by artifact creatures",
            applies: creature_cant_be_blocked_by_applies,
            amount: PreventionAmount::All,
            then: None,
        },
    ],
    block_rules: &[combat::cant_be_blocked_by_artifact_creatures],
    ..oracle::ARGOTHIAN_PIXIES
};
