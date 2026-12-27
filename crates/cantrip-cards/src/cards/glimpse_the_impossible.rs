use cantrip_api::*;
use cantrip_mechanics::{delayed, library, tokens};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library. You may play those cards this turn. At the beginning of the next end step, if
/// any of those cards remain exiled, ..." (CR 305.1, 514.2, 603.7): the delayed ability carries the cards that reached exile.
fn exile_three_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = library::exile_top_play_this_turn(g, item.controller, 3);
    delayed::at_next_end_step_about(g, item, 0, &exiled);
    Ok(())
}

/// "... put them into your graveyard, then create a 0/1 colorless Eldrazi Spawn creature token for each card put into your
/// graveyard this way. Those tokens have "Sacrifice this token: Add {C}."" (CR 603.4, 400.7, 608.2c): a card that was played,
/// or left exile and came back, is not one of them; one a replacement sends elsewhere is not put into the graveyard.
fn bin_those_still_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::still_exiled(g, g.event_objects(item));
    let moved = g.put_into_graveyard(&cards);
    let binned = moved.iter().filter(|&&card| g.obj(card).zone.is(ZoneKind::Graveyard)).count();
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::ELDRAZI_SPAWN, binned as u32)?;
    Ok(())
}

/// "If any of those cards remain exiled" (CR 603.4).
fn any_of_them_remains_exiled(q: &dyn Query, _: &Asker) -> bool {
    !library::still_exiled(q, q.event_members()).is_empty()
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_three_play_this_turn),
    delayed: &[delayed_trigger(
        bin_those_still_exiled,
        "At the beginning of the next end step, if any of those cards remain exiled, put them into your graveyard, then create a 0/1 colorless Eldrazi Spawn creature token for each card put into your graveyard this way.",
    )
    .condition(any_of_them_remains_exiled)],
    ..oracle::GLIMPSE_THE_IMPOSSIBLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
