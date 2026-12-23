use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY_LIFE_FOR_TREASURE: Question = Question::new("CreateTreasure", "pay {cost} to create a Treasure token?", "", "Pay {cost}", "Don't pay");

/// "Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure token." (CR 508.1m, 118.12, 119.4): its
/// controller is asked each time it attacks; the Treasure is created only if they pay. A player can pay life only if their life
/// total is at least that much (CR 119.4).
fn pay_life_for_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, life(1), &PAY_LIFE_FOR_TREASURE)? {
        tokens::create_treasure(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pay_life_for_a_treasure,
        "Whenever this creature attacks, you may pay 1 life. If you do, create a Treasure token.",
    )],
    ..oracle::ZHENTARIM_BANDIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
