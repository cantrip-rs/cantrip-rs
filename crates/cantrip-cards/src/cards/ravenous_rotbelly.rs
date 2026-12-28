use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, effects, select, triggers};
use cantrip_oracle as oracle;

/// "Up to three Zombies": permanents with the subtype, the word read through this card's text (CR 612.2).
const UP_TO_THREE_ZOMBIES: select::Selection = select::Selection::of(select::up_to(3), &[select::subtype_card(Subtype::Zombie)]).called("Zombie");

/// "You may sacrifice up to three Zombies. When you sacrifice one or more Zombies this way, ..." (CR 701.21a, 603.12): chosen
/// as this resolves, this creature among them if it is one; the reflexive ability counts those really sacrificed.
fn may_sacrifice_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, UP_TO_THREE_ZOMBIES)?.count() as u32;
    if sacrificed > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None, sacrificed);
    }
    Ok(())
}

/// "Each opponent sacrifices that many creatures of their choice." (CR 701.21a, 101.4)
fn each_opponent_sacrifices_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, item.x, |q, id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_sacrifice_zombies,
        "When this creature enters, you may sacrifice up to three Zombies. When you sacrifice one or more Zombies this way, each opponent sacrifices that many creatures of their choice.",
    )],
    delayed: &[delayed_trigger(
        each_opponent_sacrifices_that_many,
        "When you sacrifice one or more Zombies this way, each opponent sacrifices that many creatures of their choice.",
    )],
    ..oracle::RAVENOUS_ROTBELLY
};
