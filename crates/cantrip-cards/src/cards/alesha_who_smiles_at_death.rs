use cantrip_api::*;
use cantrip_mechanics::{hand::put_tapped_and_attacking, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

static RETURN: Question = Question::new(
    "ReturnToBattlefield",
    "pay {cost} to return the targeted creature card to the battlefield tapped and attacking?",
    "",
    "Pay {cost}",
    "Leave it",
);

/// "You may pay {W/B}{W/B}. If you do, return target creature card with power 2 or less from your graveyard to the battlefield
/// tapped and attacking." (CR 118.12, 508.4): paid once, as the ability resolves; the card attacks what its controller
/// chooses and was never declared an attacker (the rulings).
fn pay_to_return_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{W/B}{W/B}"), &RETURN)? {
        put_tapped_and_attacking(g, card, item.controller, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        pay_to_return_attacking,
        "Whenever Alesha attacks, you may pay {W/B}{W/B}. If you do, return target creature card with power 2 or less from your graveyard to the battlefield tapped and attacking.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_POWER_2_OR_LESS_IN_YOUR_GRAVEYARD])],
    ..oracle::ALESHA_WHO_SMILES_AT_DEATH
};
