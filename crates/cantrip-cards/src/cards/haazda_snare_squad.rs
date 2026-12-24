use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static QUESTION: Question = Question::new("Pay", "pay {W} to tap target creature an opponent controls?", "", "Pay {W}", "Decline");

/// "Whenever this creature attacks, you may pay {W}. If you do, tap target creature an opponent controls." (CR 603.5, 118.3, 701.26a):
/// the target is chosen as the ability goes on the stack, the payment asked as it resolves; with the target illegal by then it does
/// not resolve (CR 608.2b).
fn may_pay_to_tap_opponent_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{W}"), &QUESTION)? {
        effects::tap_targets(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ATTACKS, may_pay_to_tap_opponent_creature, "Whenever this creature attacks, you may pay {W}. If you do, tap target creature an opponent controls.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::HAAZDA_SNARE_SQUAD
};
