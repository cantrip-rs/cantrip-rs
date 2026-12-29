use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY_TO_COPY: Question = Question::new(
    "PayToCopy",
    "pay {cost} to create a token that's a copy of {subject}?",
    "One token, however much mana you have",
    "Pay {cost}",
    "Don't pay",
);

fn may_pay_to_copy_the_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(artifact) = item.subject else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), artifact, cost("{1}{U}"), &PAY_TO_COPY)? {
        g.create_token_copies(artifact, item.controller, 1)?;
    }
    Ok(())
}

/// Flying, and a trigger on each nontoken artifact that enters under its controller's control (CR 603.6a), itself if it has become one.
/// {1}{U} is paid once for one token (CR 118.12), a copy of the artifact, as it last was if it has left (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONTOKEN_ARTIFACT_YOU_CONTROL_ENTERS,
        may_pay_to_copy_the_artifact,
        "Whenever a nontoken artifact you control enters, you may pay {1}{U}. If you do, create a token that's a copy of that artifact.",
    )],
    ..oracle::REPLICATION_SPECIALIST
};
