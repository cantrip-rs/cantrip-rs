use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

fn nontoken_zombie_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    const ZOMBIE: u16 = lands::sub(Subtype::Zombie);
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && !q.obj(*new).token
                && q.controller(*new) == me.controller
                && q.chars(*new).has_subtype(lands::word(q, me.source, ZOMBIE)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

fn copy_the_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(zombie) = item.subject {
        g.create_token_copies(zombie, item.controller, 1)?;
    }
    Ok(())
}

/// "Whenever a nontoken Zombie you control enters, create a token that's a copy of that creature" (CR 603.6a, 707.2): the Zombie as it is when the
/// ability resolves, or as it last was if it has left (CR 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, nontoken_zombie_you_control_enters),
        copy_the_zombie,
        "Whenever a nontoken Zombie you control enters, create a token that's a copy of that creature.",
    )],
    ..oracle::NECRODUALITY
};
