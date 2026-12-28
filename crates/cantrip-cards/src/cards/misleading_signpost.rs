use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

/// "When this artifact enters during the declare attackers step" (CR 603.2): the step is part of the trigger event, so
/// entering in any other step triggers nothing.
fn during_declare_attackers(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() == Step::DeclareAttackers
}

/// "You may reselect which player or permanent target attacking creature is attacking." (CR 508.4, 508.5, 608.2b): the
/// creature may be any player's; declining leaves it attacking what it was.
fn reselect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    combat::may_reselect_what_it_attacks(g, item, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            reselect,
            "When this artifact enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking. (It can't attack its controller or their permanents.)",
        )
        .targets(&[targets::ATTACKING_CREATURE])
        .condition(during_declare_attackers),
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
    ],
    ..oracle::MISLEADING_SIGNPOST
};
