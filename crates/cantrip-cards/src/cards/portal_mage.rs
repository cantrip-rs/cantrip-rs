use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters during the declare attackers step" (CR 603.2): in any other step nothing triggers.
fn during_declare_attackers(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() == Step::DeclareAttackers
}

/// "You may reselect which player or permanent target attacking creature is attacking." (CR 508.7, 508.7c): what is offered is what that
/// creature's controller could attack, so never that player or their permanents.
fn reselect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    combat::may_reselect_what_it_attacks(g, item, creature)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reselect,
        "When this creature enters during the declare attackers step, you may reselect which player or permanent target attacking creature is attacking. (It can't attack its controller or their permanents.)",
    )
    .targets(&[targets::ATTACKING_CREATURE])
    .condition(during_declare_attackers)],
    ..oracle::PORTAL_MAGE
};
