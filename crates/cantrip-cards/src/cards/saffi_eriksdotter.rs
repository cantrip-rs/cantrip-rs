use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When target creature is put into your graveyard this turn" (CR 603.7b-c, 404.2): the creature watched dying, if the
/// graveyard it goes to is this ability's controller's, its owner's.
fn that_creature_goes_to_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (q.obj(me.source).owner == me.controller).then(|| triggers::this_dies(q, me.source, event)).flatten()
}

/// "Return that card to the battlefield" (CR 603.7c): the card the creature became, if it is still in the graveyard (CR 400.7e).
fn return_that_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    effects::return_what_it_became(g, creature, false, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        delayed::this_turn_watching_target_0,
        "Sacrifice Saffi Eriksdotter: When target creature is put into your graveyard this turn, return that card to the battlefield.",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, that_creature_goes_to_your_graveyard),
        return_that_card,
        "When target creature is put into your graveyard this turn, return that card to the battlefield.",
    )],
    ..oracle::SAFFI_ERIKSDOTTER
};
