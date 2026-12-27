use cantrip_api::*;
use cantrip_mechanics::{devoid, target_player_sacrifices_a_creature, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

const PAY_FOR_SACRIFICE: Question = Question::new("Pay", "pay {cost}?", "If you do, the target opponent sacrifices a creature", "Pay {cost}", "Don't pay");

/// "You may pay {1}{C}. If you do, target opponent sacrifices a creature" (CR 118.12, 107.4c, 701.21a): the opponent is chosen as the
/// ability is put on the stack above this spell, the payment made as it resolves, whatever has become of the spell.
fn may_pay_for_a_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{C}"), &PAY_FOR_SACRIFICE)? {
        target_player_sacrifices_a_creature(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    abilities: &[triggered(
        CAST_THIS_SPELL,
        may_pay_for_a_sacrifice,
        "When you cast this spell, you may pay {1}{C}. If you do, target opponent sacrifices a creature.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::BEARER_OF_SILENCE
};
