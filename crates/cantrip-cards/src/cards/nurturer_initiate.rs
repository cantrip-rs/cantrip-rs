use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may pay {1}. If you do, target creature gets +1/+1 until end of turn" (CR 118.12, 608.2c): the target is chosen as the
/// trigger goes on the stack (CR 603.3d), the payment is made as it resolves, and only the paid-for pump depends on it. An ability whose
/// target is no longer legal does not resolve, so nothing is asked (CR 608.2b).
fn pay_so_target_gets_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayForPump", "pay {cost} so target creature gets +1/+1 until end of turn?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &QUESTION)? {
        effects::target_creature_gets::<1, 1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::a_player_casts_a_spell_of_color::<{ Color::Green as u8 }>),
        pay_so_target_gets_plus_one,
        "Whenever a player casts a green spell, you may pay {1}. If you do, target creature gets +1/+1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NURTURER_INITIATE
};
