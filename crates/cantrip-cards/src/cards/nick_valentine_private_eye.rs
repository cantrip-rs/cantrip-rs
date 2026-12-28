use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// An artifact creature (CR 205.2a, 205.3): a permanent that is both an artifact and a creature. The shared type sets in
/// `triggers::types` match any one of their types, so this asks for both.
fn artifact_creature(q: &dyn Query, id: ObjectId) -> bool {
    let both = triggers::types::ARTIFACT | triggers::types::CREATURE;
    q.chars(id).types.0 & both == both
}

/// "Nick Valentine can't be blocked except by artifact creatures." (CR 509.1b): only an artifact creature may block it. Read as
/// blockers are declared, through the same `block_rules` hook as Evil Eye of Orms-by-Gore's walls rule.
fn cant_be_blocked_except_by_artifact_creatures(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || artifact_creature(q, blocker)
}

/// "Whenever Nick Valentine or another artifact creature you control dies" (CR 700.4, 603.10a): the dying permanent as it last
/// was on the battlefield (`triggers::dying`), under the controller it last had, which must be the ability's controller. Nick
/// itself counts, and so does an artifact creature dying in the same event as Nick.
fn this_or_another_artifact_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, artifact_creature)?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

const MAY_INVESTIGATE: Question = Question::new("Investigate", "investigate?", "", "Investigate", "Don't investigate");

/// "You may investigate" (CR 701.16a, 603.2): asked of the ability's controller, and a yes creates one Clue.
fn may_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_INVESTIGATE))? {
        tokens::investigate(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_or_another_artifact_creature_you_control_dies),
            may_investigate,
            "Whenever Nick Valentine or another artifact creature you control dies, you may investigate.",
        ),
    ],
    block_rules: &[cant_be_blocked_except_by_artifact_creatures],
    ..oracle::NICK_VALENTINE_PRIVATE_EYE
};

/// Clues come from the investigate above, so the card carries the Clue token.
pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
