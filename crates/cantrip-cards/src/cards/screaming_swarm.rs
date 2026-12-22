use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever you attack with one or more creatures" (CR 508.1m, 603.2c): one trigger for the declaration of attackers, which carries
/// how many were declared, for "that many".
fn you_attack_counting_attackers(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count } if *player == me.controller => Some(Fired { subject: Target::None, data: [*count, 0] }),
        _ => None,
    }
}

/// "Target player mills that many cards" (CR 701.17a, 608.2b): as many as the creatures declared.
fn target_player_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, item.data[0]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, you_attack_counting_attackers),
            target_player_mills_that_many,
            "Whenever you attack with one or more creatures, target player mills that many cards.",
        )
        .targets(&[targets::PLAYER]),
        ability(cost("{2}{U}"), effects::put_this_into_library_below::<1>, "{2}{U}: Put this card from your graveyard into your library second from the top.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::SCREAMING_SWARM
};
