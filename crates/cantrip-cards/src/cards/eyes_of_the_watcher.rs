use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_TO_SCRY: Question = Question::new("ScryTwo", "pay {cost} to scry 2?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, scry 2." (CR 608.2d, 118.12, 701.22a) as the trigger resolves: its controller is asked whether to
/// pay {1}, and scries 2 only if they did.
fn may_pay_one_then_scry_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_TO_SCRY)? {
        effects::scry_two(g, item)?;
    }
    Ok(())
}

/// "Whenever you cast an instant or sorcery spell, you may pay {1}. If you do, scry 2." (CR 603.2, 601.2i).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_instant_or_sorcery),
        may_pay_one_then_scry_two,
        "Whenever you cast an instant or sorcery spell, you may pay {1}. If you do, scry 2.",
    )],
    ..oracle::EYES_OF_THE_WATCHER
};
