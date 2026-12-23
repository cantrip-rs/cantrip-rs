use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Any player may pay {1}" (CR 101.4): asked of each player in turn order, the active player first, until one pays.
static PAY_ONE: Question = Question::new(
    "Pay",
    "pay {cost} so that no damage is prevented?",
    "If no player pays, the next damage from the chosen source to you this turn is prevented",
    "Pay {cost}",
    "Decline",
);

/// Any player may pay {1}. If no one does, choose a source as the ability resolves and prevent its next damage to you this turn
/// (CR 609.7a, 615.8).
fn any_player_may_pay_then_protect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let payers: Vec<PlayerId> = g.state().apnap().collect();
    for payer in payers {
        if g.may_pay(g.item_asker(item, payer), item.object, cost("{1}"), &PAY_ONE)? {
            return Ok(());
        }
    }
    prevention::resolve_next_time_chosen_source_would_damage_you(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        any_player_may_pay_then_protect,
        "{1}: Any player may pay {1}. If no one does, the next time a source of your choice would deal damage to you this turn, prevent that damage.",
    )],
    granted_preventions: &[GrantedPreventionDef {
        text: "The next time a source of your choice would deal damage to you this turn, prevent that damage.",
        ..prevention::FROM_CHOSEN_SOURCE
    }],
    ..oracle::RHYSTIC_CIRCLE
};
