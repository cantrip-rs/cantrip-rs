use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a spell or ability an opponent controls destroys a noncreature permanent you control" (CR 603.10a, 701.8b): only what an
/// effect that says "destroy" removed, wherever a replacement effect sent it, never a sacrifice, an exile or a permanent destroyed by a
/// rule. The permanent's types and controller are those it had as it left (CR 608.2h), and this enchantment's own destruction counts
/// (the ruling). The subject is the opponent who controls the spell or ability, the one the target is found for.
fn an_opponent_destroys_your_noncreature_permanent(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, reason: ZoneReason::Destroy | ZoneReason::DestroyNoRegen, .. } = event else { return None };
    let was = q.state().last_known(*old).filter(|_| from.is(ZoneKind::Battlefield))?;
    let by = q.effect_controller()?;
    if was.controller != asker.controller || was.types.has(CardType::Creature) || !q.state().opponents(asker.controller).any(|opponent| opponent == by) {
        return None;
    }
    Fired::about(Target::Player(by))
}

/// "Target permanent that opponent controls" (CR 603.3d): any permanent under the control of the player the trigger is about.
fn permanent_that_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponent_destroys_your_noncreature_permanent),
        effects::may_destroy_first_target,
        "Whenever a spell or ability an opponent controls destroys a noncreature permanent you control, you may destroy target permanent that opponent controls.",
    )
    .targets(&[target(permanent_that_opponent_controls)])],
    ..oracle::KARMIC_JUSTICE
};
