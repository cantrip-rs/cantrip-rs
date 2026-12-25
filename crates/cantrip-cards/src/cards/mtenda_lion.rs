use cantrip_api::*;
use cantrip_mechanics::{prevention, triggers};
use cantrip_oracle as oracle;

const PAY_TO_PREVENT: Question = Question::new(
    "Pay",
    "pay {cost} to prevent all combat damage that would be dealt by this creature this turn?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever this creature attacks, defending player may pay {U}. If that player does, prevent all combat damage that would be
/// dealt by this creature this turn" (CR 508.1, 118.12, 615.1). The defending player is the player the creature attacked
/// (CR 508.5), who pays, not this creature's controller. The prevention is about this creature, so it lists
/// `COMBAT_DAMAGE_DEALT_BY` as its `granted_preventions` entry 0.
fn defending_player_may_pay(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, defending), item.object, Cost::mana(mana("{U}")), &PAY_TO_PREVENT)? {
        prevention::this_turn(g, item, Target::None, 0, Shield::All);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_may_pay,
        "Whenever this creature attacks, defending player may pay {U}. If that player does, prevent all combat damage that would be dealt by this creature this turn.",
    )],
    granted_preventions: &[prevention::COMBAT_DAMAGE_DEALT_BY.text("Prevent all combat damage that would be dealt by this creature this turn.")],
    ..oracle::MTENDA_LION
};
