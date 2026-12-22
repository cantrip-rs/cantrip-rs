use cantrip_api::*;
use cantrip_mechanics::{targets, triggers, undying};
use cantrip_oracle as oracle;

/// "When this creature enters, exile it unless you sacrifice another creature." (CR 118.12a, 701.21a): a player with no other
/// creature to sacrifice is not asked (CR 118.3).
fn exile_it_unless_you_sacrifice_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another_creature = sacrifice(1, targets::filters::another_creature);
    if !g.may_pay(g.item_asker(item, item.controller), item.object, another_creature, &PAY_QUESTION)? {
        g.exile(item.object);
    }
    Ok(())
}

static PAY_QUESTION: Question =
    Question::new("Pay", "sacrifice another creature, or exile {subject}?", "", "Sacrifice a creature", "Exile {subject}").no_default();

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_it_unless_you_sacrifice_another_creature,
            "When this creature enters, exile it unless you sacrifice another creature.",
        ),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::DEMONLORD_OF_ASHMOUTH
};
