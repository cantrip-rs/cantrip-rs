use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to create a 3/2 colorless Eldrazi Horror creature token?", "", "Pay {cost}", "Don't pay");

/// "A 3/2 colorless Eldrazi Horror creature token".
pub static HORROR: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(2),
    ..token!(Eldrazi Horror)
};

/// "You may pay {2}. If you do, create a 3/2 colorless Eldrazi Horror creature token" (CR 118.12): the payment is chosen
/// as the ability resolves, and the token is made under its controller's control.
fn pay_for_a_horror(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}"), &PAY)? {
        return Ok(());
    }
    tokens::create(g, item.controller, &HORROR, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&HORROR];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_then_discard,
            "Whenever this creature deals combat damage to a player, you may draw a card. If you do, discard a card.",
        ),
        triggered(
            triggers::YOU_DISCARD_A_CREATURE_CARD,
            pay_for_a_horror,
            "Whenever you discard a creature card, you may pay {2}. If you do, create a 3/2 colorless Eldrazi Horror creature token.",
        ),
    ],
    ..oracle::WHARF_INFILTRATOR
};
