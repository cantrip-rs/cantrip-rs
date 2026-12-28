use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 3/1 red Elemental enchantment creature token with haste?", "", "Pay {cost}", "Don't pay");

/// The 3/1 red Elemental enchantment creature token with haste (CR 111.4, 205.2a, 702.10).
static ELEMENTAL_ENCHANTMENT: CardDef = CardDef { types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]), ..tokens::ELEMENTAL_3_1_RED_HASTE };

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_ENCHANTMENT];

fn may_pay_for_an_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{R}"), &PAY)? {
        tokens::create(g, item.controller, &ELEMENTAL_ENCHANTMENT, 1)?;
    }
    Ok(())
}

/// "Haste" (core keyword, read from the card's JSON). "Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do,
/// create a 3/1 red Elemental enchantment creature token with haste" (CR 603.2, 118.12, 111.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        may_pay_for_an_elemental,
        "Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do, create a 3/1 red Elemental enchantment creature token with haste.",
    )],
    ..oracle::SATYR_NYX_SMITH
};
