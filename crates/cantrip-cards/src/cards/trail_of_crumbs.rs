use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("Pay", "pay {cost} to look at the top two cards of your library?", "You may reveal a permanent card from among them and put it into your hand", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, look at the top two cards of your library. You may reveal a permanent card from among them and
/// put it into your hand. Put the rest on the bottom of your library in any order." (CR 608.2d, 118.12, 701.20a, 110.4): paid
/// once, as this resolves.
fn pay_to_look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY)? {
        look_at_top(g, item.controller, item.object, 2, (0, 1), true, targets::is_permanent_card, Rest::BottomChosen)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, tokens::create_a_food_token, "When this enchantment enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_subtype::<{ lands::sub(Subtype::Food) }>),
            pay_to_look,
            "Whenever you sacrifice a Food, you may pay {1}. If you do, look at the top two cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
    ],
    ..oracle::TRAIL_OF_CRUMBS
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
