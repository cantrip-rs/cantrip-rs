use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{pump, spent, targets};
use cantrip_oracle as oracle;

const PAY_X: Question = Question::new(
    "PumpXPlus0",
    "pay {X}?",
    "If you do, target creature gets +X/+0 until end of turn",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {X}. If you do, target creature gets +X/+0 until end of turn." The target is chosen as the ability goes on the
/// stack (CR 603.3d); X is chosen and paid as it resolves (CR 107.3f, 118.12), 0 included. Declining pays nothing and gives no
/// pump. With the target gone the core does not resolve the ability (CR 608.2b).
fn pay_x_then_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}"), PayX::ANY, &PAY_X)? else {
        return Ok(());
    };
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, x as i32, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            pay_x_then_pump,
            "When this creature enters, you may pay {X}. If you do, target creature gets +X/+0 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            THIS_ENTERS,
            spent::sacrifice_this_unless_spent::<{ Mana::B as u8 }>,
            "When this creature enters, sacrifice it unless {B} was spent to cast it.",
        ),
    ],
    ..oracle::SQUEALING_DEVIL
};
