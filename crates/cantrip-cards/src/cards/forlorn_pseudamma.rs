use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 2/2 black Zombie enchantment creature token?", "", "Pay {cost}", "Don't pay");

/// The 2/2 black Zombie enchantment creature token (CR 111.4, 205.2a).
static ZOMBIE_ENCHANTMENT: CardDef = CardDef { types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]), ..tokens::ZOMBIE };

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_ENCHANTMENT];

fn may_pay_for_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{B}"), &PAY)? {
        tokens::create(g, item.controller, &ZOMBIE_ENCHANTMENT, 1)?;
    }
    Ok(())
}

/// "Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature
/// token" (CR 603.2, 118.12, 111.4). Intimidate is the core keyword, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        may_pay_for_a_zombie,
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature token.",
    )],
    ..oracle::FORLORN_PSEUDAMMA
};
