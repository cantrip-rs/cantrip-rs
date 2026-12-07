use cantrip_api::*;
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "Whenever another source you control deals exactly 1 damage to a permanent or player" (CR 120.2, 603.2, 603.2c): damage a
/// source other than this creature dealt while its controller controlled it (a spell, an ability's source or a permanent, even
/// one that has since left; `Event::Damage::controller`), combat or not, whose amount - once replaced and prevented - is 1
/// (CR 120.4b; damage of 0 is no event, CR 120.8). Each source's damage to each recipient is its own event and so its own
/// trigger (CR 603.2c; the 2022-10-07 ruling). The recipient is the trigger's subject ("that permanent or player").
fn another_source_you_control_deals_exactly_one(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target, amount: 1, controller, .. } if *controller == me.controller && *source != me.source => Fired::about(*target),
        _ => None,
    }
}

/// "Ghyrson Starn deals 2 damage to that permanent or player." (CR 120.2b): the damage is dealt by this creature, to the
/// trigger's subject, which if it has left the battlefield is a new object that takes none (CR 400.7).
fn two_damage_to_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.subject, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            when_asked(EventMask::DAMAGE, another_source_you_control_deals_exactly_one),
            two_damage_to_subject,
            "Three Autostubs — Whenever another source you control deals exactly 1 damage to a permanent or player, Ghyrson Starn deals 2 damage to that permanent or player.",
        ),
    ],
    ..oracle::GHYRSON_STARN_KELERMORPH
};
