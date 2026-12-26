use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, lands, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} so that the target Knight isn't destroyed?", "", "Pay {cost}", "Destroy it");

/// "You may pay {U}. If you don't, destroy target Knight and it can't be regenerated." (CR 118.12a, 701.8, 701.19c): the Knight was
/// targeted as the ability was put on the stack, and the payment is chosen as it resolves.
fn pay_or_destroy_the_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{U}"), &PAY)? {
        effects::destroy_first_target_no_regen(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        triggered(
            triggers::THIS_ENTERS,
            pay_or_destroy_the_knight,
            "When this creature enters, you may pay {U}. If you don't, destroy target Knight and it can't be regenerated.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Knight) }>)]),
    ],
    ..oracle::KNIGHT_OF_THE_MISTS
};
