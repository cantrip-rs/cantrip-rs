use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

const PAY_EIGHT_TO_PUMP: Question = Question::new("PumpWithHistoric", "pay {8} to give your creatures +X/+X?", "", "Pay {8}", "Don't pay");

/// "You may pay {8}. If you do, creatures you control get +X/+X until end of turn, where X is the number of historic permanents you
/// control" (CR 608.2d, 118.12, 611.2c): asked as it resolves, and X counted after the payment, over the permanents then on the battlefield.
fn pay_eight_for_historic_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.may_pay(g.item_asker(item, you), item.object, cost("{8}"), &PAY_EIGHT_TO_PUMP)? {
        return Ok(());
    }
    let x = g.permanents_of(you).into_iter().filter(|&id| triggers::is_historic_chars(&g.chars(id))).count() as i32;
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == you, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
            tokens::create_a_soldier,
            "Whenever you cast a historic spell, create a 1/1 white Soldier creature token.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            pay_eight_for_historic_pump,
            "Whenever Alistair attacks, you may pay {8}. If you do, creatures you control get +X/+X until end of turn, where X is the number of historic permanents you control.",
        ),
    ],
    ..oracle::ALISTAIR_THE_BRIGADIER
};
