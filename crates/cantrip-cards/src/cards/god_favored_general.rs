use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create two 1/1 white Soldier enchantment creature tokens?", "", "Pay {cost}", "Don't pay");

/// The 1/1 white Soldier enchantment creature token (CR 111.4, 205.2a).
static SOLDIER_ENCHANTMENT: CardDef = CardDef { types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]), ..tokens::SOLDIER };

pub static EXTRA: &[&CardDef] = &[&SOLDIER_ENCHANTMENT];

fn may_pay_for_two_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{W}"), &PAY)? {
        tokens::create(g, item.controller, &SOLDIER_ENCHANTMENT, 2)?;
    }
    Ok(())
}

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature
/// tokens" (CR 603.2, 118.12, 111.4): both tokens come from the one payment.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        may_pay_for_two_soldiers,
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature tokens.",
    )],
    ..oracle::GOD_FAVORED_GENERAL
};
