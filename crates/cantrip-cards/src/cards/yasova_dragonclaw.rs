use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Gain control of target creature an opponent controls with power less than Yasova Dragonclaw's power" (CR 115.1, 208.1): both
/// powers are read as the target is chosen and again as the trigger resolves (CR 608.2b).
fn creature_an_opponent_controls_with_less_power(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    targets::creature_filter(q, asker, t)
        && q.controller(id) != asker.controller
        && matches!((q.chars(id).power, q.chars(asker.source).power), (Some(p), Some(limit)) if p < limit)
}

/// "You may pay {1}{U/R}{U/R}. If you do, gain control of target creature ... until end of turn, untap that creature, and it gains
/// haste until end of turn" (CR 118.12, 608.2c, 611.2a, 701.26b). The payment is made as the trigger resolves; the target was checked
/// when resolution began, so nothing changes hands if it is no longer legal (CR 608.2b).
fn may_pay_to_steal_target_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost} to gain control of target creature?", "", "Pay {cost}", "Decline");
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{U/R}{U/R}"), &QUESTION)? {
        g.end_sentence();
        effects::gain_control_untap_haste_until_end_of_turn(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        may_pay_to_steal_target_until_end_of_turn,
        "At the beginning of combat on your turn, you may pay {1}{U/R}{U/R}. If you do, gain control of target creature an opponent controls with power less than Yasova Dragonclaw's power until end of turn, untap that creature, and it gains haste until end of turn.",
    )
    .targets(&[target(creature_an_opponent_controls_with_less_power)])],
    ..oracle::YASOVA_DRAGONCLAW
};
