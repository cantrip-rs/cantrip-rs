use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a permanent becomes untapped" (CR 701.26b, 603.2c): each permanent that becomes untapped is an event of its
/// own, so a simultaneous untap triggers the Orb once per permanent. The ability is about that permanent; who its controller
/// is is read as the ability resolves (CR 608.2h).
fn a_permanent_becomes_untapped(_q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    let Event::Untapped { permanent } = event else { return None };
    Fired::about(Target::Object(*permanent))
}

/// "... that permanent's controller mills a card" (CR 701.17a): the permanent's controller as the ability resolves, or as it
/// last existed if it has left the battlefield (CR 608.2h, 113.7a). A controller who has left the game has no library
/// (CR 800.4a), so milling moves nothing.
fn that_permanents_controller_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(permanent);
    g.mill(controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::UNTAPPED, a_permanent_becomes_untapped),
        that_permanents_controller_mills_a_card,
        "Whenever a permanent becomes untapped, that permanent's controller mills a card.",
    )],
    ..oracle::MESMERIC_ORB
};
