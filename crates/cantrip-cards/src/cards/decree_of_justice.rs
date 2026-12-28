use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const PAY_X_FOR_SOLDIERS: Question = Question::new(
    "DecreeOfJusticeSoldiers",
    "pay {X}?",
    "If you do, create X 1/1 white Soldier creature tokens.",
    "Pay {cost}",
    "Don't pay",
)
.no_default();

/// "Create X 4/4 white Angel creature tokens with flying." (CR 111.1, 107.3): X is the one announced for the spell, and all of the
/// tokens are created at once, as one event.
fn create_x_angels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_ANGEL, u32::from(item.x))?;
    Ok(())
}

/// "When you cycle this card, you may pay {X}. If you do, create X 1/1 white Soldier creature tokens." (CR 107.3f, 118.12, 111.1): X is
/// chosen as the cost is paid, 0 included; declining creates nothing.
fn pay_x_create_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(x) = g.may_pay_x(g.item_asker(item, item.controller), item.object, cost("{X}"), PayX::ANY, &PAY_X_FOR_SOLDIERS)? else {
        return Ok(());
    };
    tokens::create(g, item.controller, &tokens::SOLDIER, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_x_angels),
    abilities: &[
        triggers::cycling(mana("{2}{W}"), "Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            pay_x_create_soldiers,
            "When you cycle this card, you may pay {X}. If you do, create X 1/1 white Soldier creature tokens.",
        ),
    ],
    ..oracle::DECREE_OF_JUSTICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL, &tokens::SOLDIER];
