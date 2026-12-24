use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target player mills that many cards" (CR 701.17a, 608.2b): as many as the creatures declared.
fn target_player_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, item.data[0]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_counting_attackers),
            target_player_mills_that_many,
            "Whenever you attack with one or more creatures, target player mills that many cards.",
        )
        .targets(&[targets::PLAYER]),
        ability(cost("{2}{U}"), effects::put_this_into_library_below::<1>, "{2}{U}: Put this card from your graveyard into your library second from the top.")
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::SCREAMING_SWARM
};
