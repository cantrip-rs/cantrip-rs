use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayToCopy", "pay {cost} to create a token that's a copy of {subject}?", "It gains haste and is sacrificed at the next end step", "Pay {cost}", "Don't pay");

/// "Whenever another nontoken legendary permanent you control enters" (CR 603.6a, 205.4d), an ability about that permanent.
fn another_nontoken_legendary_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let &Event::ZoneChange { new, .. } = event else { return None };
    if new == me.source {
        return None;
    }
    triggers::this_or_another_nontoken_legendary_permanent_you_control_enters(q, me, event)?;
    Fired::about(Target::Object(new))
}

/// "You may pay {1}. If you do, ..." (CR 118.12, 608.2h): the permanent as it is or last was, whatever became of it since it entered.
fn pay_for_a_hasty_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(permanent) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), permanent, cost("{1}"), &PAY)? {
        return Ok(());
    }
    let values = g.copiable_values(permanent);
    copy::create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::Indefinite, 0)
}

pub static CARD: CardDef = CardDef {
    legend_rule_exempt: &[targets::token_you_control],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_legendary_permanent_you_control_enters),
        pay_for_a_hasty_copy,
        "Whenever another nontoken legendary permanent you control enters, you may pay {1}. If you do, create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::CADRIC_SOUL_KINDLER
};
