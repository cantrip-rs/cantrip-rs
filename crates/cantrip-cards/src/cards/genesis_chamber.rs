use cantrip_api::*;
use cantrip_mechanics::{source_is_untapped, tokens};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature enters" (CR 603.6a): any player's creature that is not a token. The entering
/// creature is the trigger's subject, so the Myr goes to its controller (not to the Chamber's).
fn a_nontoken_creature_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Creature) && !q.obj(*new).token =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "that creature's controller creates a 1/1 colorless Myr artifact creature token" (CR 111.1): one Myr under the entering
/// creature's controller, as the ability resolves. The creature is the trigger's subject, not the Chamber's controller.
fn its_controller_creates_a_myr(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        let controller = g.controller(creature);
        tokens::create(g, controller, &tokens::MYR, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_nontoken_creature_enters),
        its_controller_creates_a_myr,
        "Whenever a nontoken creature enters, if this artifact is untapped, that creature's controller creates a 1/1 colorless Myr artifact creature token.",
    )
    .condition(source_is_untapped)],
    ..oracle::GENESIS_CHAMBER
};

pub static EXTRA: &[&CardDef] = &[&tokens::MYR];
