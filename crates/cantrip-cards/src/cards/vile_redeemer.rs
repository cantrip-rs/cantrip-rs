use cantrip_api::*;
use cantrip_mechanics::{devoid, history, tokens::{create, ELDRAZI_SCION}, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

const PAY_FOR_SCIONS: Question =
    Question::new("Pay", "pay {cost}?", "If you do, create an Eldrazi Scion for each nontoken creature that died under your control this turn", "Pay {cost}", "Don't pay");

/// "You may pay {C}. If you do, create a 1/1 colorless Eldrazi Scion creature token for each nontoken creature that died under your
/// control this turn" (CR 118.12, 700.4, 608.2h): counted from the turn's history, whoever owned the creatures.
fn may_pay_for_scions(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{C}"), &PAY_FOR_SCIONS)? {
        let died = history::creatures_died_this_turn_that(g, Some(you), |l| !g.obj(l.id).token);
        create(g, you, &ELDRAZI_SCION, died as u32)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        may_pay_for_scions,
        "When you cast this spell, you may pay {C}. If you do, create a 1/1 colorless Eldrazi Scion creature token for each nontoken creature that died under your control this turn. Those tokens have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::VILE_REDEEMER
};

pub static EXTRA: &[&CardDef] = &[&ELDRAZI_SCION];
