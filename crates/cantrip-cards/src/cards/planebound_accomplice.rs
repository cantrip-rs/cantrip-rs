use cantrip_api::*;
use cantrip_mechanics::{delayed, hand};
use cantrip_oracle as oracle;

/// "{R}: You may put a planeswalker card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step."
/// (CR 603.7): the planeswalker put onto the battlefield is sacrificed at the next end step, about that object only; one that
/// left and returned is a new object and is not sacrificed (CR 400.7).
fn put_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(entered) = hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Planeswalker))? else { return Ok(()) };
    if g.is_on_battlefield(entered) {
        delayed::at_next_end_step(g, item, 0, Target::Object(entered));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}"),
        put_planeswalker,
        "{R}: You may put a planeswalker card from your hand onto the battlefield. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it.")],
    ..oracle::PLANEBOUND_ACCOMPLICE
};
