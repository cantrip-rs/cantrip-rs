use cantrip_api::*;
use cantrip_mechanics::{echo, players};
use cantrip_oracle as oracle;

/// Echo {0} (CR 702.30a), and "When this creature's echo cost is paid": paying is the event, seen only while the creature has the
/// abilities it prints (CR 603.2), so one that lost them with echo already on the stack stays and nobody draws. The trigger is the
/// card's `delayed` ability, put on the stack after echo has resolved.
fn pay_echo(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = echo::pay_or_sacrifice(g, item, cost("{0}"), &echo::PAY)?;
    if paid && g.chars(item.object).abilities().any(|a| a == item.ability) {
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[echo::ability(
        pay_echo,
        "Echo {0} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)",
    )],
    delayed: &[delayed_trigger(
        players::each_other_player_may_draw_up_to::<3>,
        "When this creature's echo cost is paid, each opponent may draw up to three cards.",
    )],
    ..oracle::SHAH_OF_NAAR_ISLE
};
