use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Hellkite Charger", "pay {cost} to untap the attackers and add a combat phase?", "", "Pay {cost}", "Decline");

/// "Whenever this creature attacks, you may pay {5}{R}{R}. If you do, untap all attacking creatures and after this phase, there is an
/// additional combat phase." The controller may pay as it resolves (CR 118.12a); if they do, the shared
/// `untap_attackers_and_add_a_combat_phase` runs (CR 500.8, 701.26a). Each attack triggers it, so an additional combat's attack does too.
fn pay_to_untap_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{5}{R}{R}"), &PAY)? {
        effects::untap_attackers_and_add_a_combat_phase(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_to_untap_and_add_a_combat_phase,
        "Whenever this creature attacks, you may pay {5}{R}{R}. If you do, untap all attacking creatures and after this phase, there is an additional combat phase.",
    )],
    ..oracle::HELLKITE_CHARGER
};
