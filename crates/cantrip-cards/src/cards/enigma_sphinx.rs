use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature is put into your graveyard from the battlefield" (CR 603.6c, 603.10a): the graveyard of the player who
/// controlled it there. A card goes to its owner's graveyard (CR 400.3), so one its controller doesn't own does not trigger.
fn this_is_put_into_your_graveyard(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, to, .. } = event else { return None };
    if *old == me.source && from.is(ZoneKind::Battlefield) && *to == Zone::graveyard(me.controller) {
        return Fired::PLAIN;
    }
    None
}

/// "Put it into your library third from the top" (CR 401.7): the card it became, if it is still in the graveyard (CR 400.7e), with two
/// cards above it, or on the bottom of a library of fewer.
fn third_from_the_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.object);
    g.put_into_library(&cards, LibraryPlace::FromTop(2));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::CASCADE,
        triggered(
            when_asked(EventMask::ZONE_CHANGE, this_is_put_into_your_graveyard),
            third_from_the_top,
            "When this creature is put into your graveyard from the battlefield, put it into your library third from the top.",
        ),
    ],
    ..oracle::ENIGMA_SPHINX
};
