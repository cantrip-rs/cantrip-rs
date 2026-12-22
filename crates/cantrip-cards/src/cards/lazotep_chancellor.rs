use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to amass Zombies 2?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, amass Zombies 2." (CR 118.12, 701.47a)
fn may_pay_to_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        amass_zombies::<2>(g, item)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOU_DISCARD, may_pay_to_amass, "Whenever you discard a card, you may pay {1}. If you do, amass Zombies 2.")],
    ..oracle::LAZOTEP_CHANCELLOR
};
