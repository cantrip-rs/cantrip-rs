use cantrip_api::*;
use cantrip_mechanics::suspend::is_suspended;
use cantrip_mechanics::{choose, partner_with, triggers};
use cantrip_oracle as oracle;

/// "Choose a suspended card you own and remove that many time counters from it" (CR 608.2d, 702.62b): not a target, chosen as the
/// ability resolves; as many as it has if it has fewer (CR 609.3). With none suspended nothing happens.
fn hurry_a_suspended_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let suspended = g.state().zone(Zone::exile(you)).iter().filter(|&&id| is_suspended(g, id)).map(|&id| Target::Object(id)).collect();
    if let Some(Target::Object(card)) = choose::one_target(g, you, item.object, suspended, "Choose a suspended card you own.")? {
        let amount = i32::try_from(item.matched_damage_amount()).unwrap_or(i32::MAX);
        g.remove_counters(card, CounterKind::Time, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Rory Williams",
            "Partner with Rory Williams (When this creature enters, target player may put Rory into their hand from their library, then shuffle.)"
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            hurry_a_suspended_card,
            "Whenever Amy Pond deals combat damage to a player, choose a suspended card you own and remove that many time counters from it.",
        )
        .damage_amount(),
    ],
    ..oracle::AMY_POND
};
