use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target legendary permanent you control" (CR 115.1, 109.5, 205.4a).
fn another_legendary_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::LEGENDARY_PERMANENT.filter)(q, asker, t)
        && t != Target::Object(asker.source)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "That permanent gains indestructible for as long as you control Thancred Waters" (CR 611.2b, 702.12b): an effect that
/// never begins if Thancred has left the battlefield or changed controller by the time this resolves (the ruling of
/// 2025-06-06).
fn gains_indestructible_while_you_control_thancred(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, permanent, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::WhileSourceControlled);
    Ok(())
}

/// Flash is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            gains_indestructible_while_you_control_thancred,
            "Royal Guard — When Thancred Waters enters, another target legendary permanent you control gains indestructible for as long as you control Thancred Waters.",
        )
        .targets(&[target(another_legendary_permanent_you_control)]),
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            effects::this_gains_indestructible,
            "Whenever you cast a noncreature spell, Thancred Waters gains indestructible until end of turn.",
        ),
    ],
    ..oracle::THANCRED_WATERS
};
