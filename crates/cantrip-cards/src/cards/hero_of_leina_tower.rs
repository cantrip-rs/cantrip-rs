use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

static PAY_X: Question = Question::new(
    "PutCounters",
    "pay {X}?",
    "Put X +1/+1 counters on this creature",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "You may pay {X}. If you do, put X +1/+1 counters on this creature" (CR 107.3f, 118.12): X is chosen and paid as the ability resolves,
/// 0 included, and the counters are put on in the same resolution. A creature that has left the battlefield gets none, though its
/// controller may still pay (CR 400.7).
fn pay_x_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}"), PayX::ANY, &PAY_X)? {
        g.add_counters(item.object, CounterKind::PlusOne, x as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        pay_x_then_counters,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, you may pay {X}. If you do, put X +1/+1 counters on this creature.",
    )],
    ..oracle::HERO_OF_LEINA_TOWER
};
