use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}. If you do, create a token that's a copy of that artifact" (CR 118.12, 608.2h): one that has left is copied as it last
/// was.
fn pay_for_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(artifact) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), artifact, cost("{2}"), &PAY)? {
        return Ok(());
    }
    g.create_token_copies_of(g.copiable_values(artifact), item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_you_control_enters::<{ CardType::Artifact as u8 }>),
        pay_for_a_copy,
        "Whenever another nontoken artifact you control enters, you may pay {2}. If you do, create a token that's a copy of that artifact.",
    )],
    ..oracle::MIRRORWORKS
};
