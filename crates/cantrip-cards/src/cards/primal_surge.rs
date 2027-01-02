use cantrip_api::*;
use cantrip_mechanics::{effects, targets, top_of_library};
use cantrip_oracle as oracle;

const PUT: Question = Question::new("PrimalSurge", "put the exiled card onto the battlefield?", "If you do, Primal Surge goes on to the next card", "Put it", "Leave it");

/// "Exile the top card of your library. If it's a permanent card, you may put it onto the battlefield. If you do, repeat this
/// process." (CR 110.4, 118.12, 608.2c): the process stops at a card that isn't a permanent card, one that can't enter, or one
/// its owner leaves in exile, and at an empty library (the rulings). "If you do" is the choice made, whatever then happened.
fn surge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    loop {
        let top = top_of_library(g, you, 1);
        let Some(card) = g.exile_all(&top).first().copied() else { return Ok(()) };
        g.end_sentence();
        if !g.obj(card).zone.is(ZoneKind::Exile)
            || !targets::is_permanent_card(&g.chars(card))
            || !effects::ask_may_enter(g, you, item.object, &[(card, you)], Purpose::Ask(&PUT))?
        {
            return Ok(());
        }
        g.put_onto_battlefield(card, you, false)?;
        g.end_sentence();
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], surge), ..oracle::PRIMAL_SURGE };
