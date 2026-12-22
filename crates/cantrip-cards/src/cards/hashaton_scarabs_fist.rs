use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a tapped token that's a copy of {subject}, except it's a 4/4 black Zombie?", "", "Pay {cost}", "Don't pay");

/// "You may pay {2}{U}. If you do, create a tapped token that's a copy of that card, except it's a 4/4 black Zombie." (CR 118.12,
/// 608.2d, 707.2, 707.9b, 205.1a, 608.2h, 110.5b): paid as the ability resolves, whether or not the card is still where the discard
/// left it - the copy is of the card as it last existed there (CR 608.2h), a Zombie instead of its creature types and black
/// instead of its colors, the rest of it kept (`copy::copy_except_its_a`), and enters tapped.
fn pay_for_a_zombie_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), card, cost("{2}{U}"), &PAY)? {
        return Ok(());
    }
    let values = copy::copy_except_its_a(g, item.object, card, Subtype::Zombie, ColorSet::of(Color::Black), 4, 4);
    g.create_token_copies_tapped(values, item.controller, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD_A_CREATURE_CARD,
        pay_for_a_zombie_copy,
        "Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped token that's a copy of that card, except it's a 4/4 black Zombie.",
    )],
    ..oracle::HASHATON_SCARABS_FIST
};
