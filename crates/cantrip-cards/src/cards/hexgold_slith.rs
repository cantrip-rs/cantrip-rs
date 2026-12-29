use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForFirstStrike", "pay {cost} to give {subject} first strike until end of turn?", "", "Pay {cost}", "Don't pay");

/// "You may pay {E}{E}. If you do, it gains first strike until end of turn." (CR 118.12, 107.14, 702.7)
fn may_pay_for_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(2), &PAY)? {
        effects::this_gains_until_end_of_turn(g, item, Keyword::FirstStrike)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::THIS_ATTACKS,
            may_pay_for_first_strike,
            "Whenever this creature attacks, you may pay {E}{E}. If you do, it gains first strike until end of turn.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::plus_one_counter_on_this,
            "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    ],
    ..oracle::HEXGOLD_SLITH
};
