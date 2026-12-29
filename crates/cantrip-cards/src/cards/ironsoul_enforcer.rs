use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or a commander you control attacks alone" (CR 506.5, 903.3): the only declared attacker is this creature,
/// or a commander this ability's controller controls; one that is both triggers once.
fn this_or_your_commander_attacks_alone(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks_alone(q, me, event)?;
    let Target::Object(attacker) = fired.subject else { return None };
    (attacker == me.source || q.obj(attacker).commander).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, this_or_your_commander_attacks_alone),
        effects::return_first_target_to_battlefield,
        "Whenever this creature or a commander you control attacks alone, return target artifact card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::IRONSOUL_ENFORCER
};
