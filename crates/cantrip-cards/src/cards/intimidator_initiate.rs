use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may pay {1}. If you do, target creature can't block this turn" (CR 118.12, 608.2c): the same shape as Frenzied Goblin's
/// pay-for-a-restriction, with {1} for {R}. The target is chosen as the trigger goes on the stack, before any payment (CR 603.3d);
/// the payment is made as it resolves, and only the paid-for effect depends on it.
fn pay_so_target_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayForBlockRestriction", "pay {cost} so target creature can't block this turn?", "", "Pay {cost}", "Don't pay");
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &QUESTION)?;
    if paid {
        effects::first_target_cant_block_this_turn(g, item)?;
    }
    Ok(())
}

/// "Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't block this turn" (CR 603.2, 601.2i):
/// any player's red spell, judged on the spell as it stands on the stack once cast (CR 603.2c: one cast, one trigger).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Red as u8 }>),
        pay_so_target_cant_block,
        "Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::INTIMIDATOR_INITIATE
};
