use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Tap all creatures defending player controls." (CR 701.26a, 508.5): all at once, and no other opponent's.
fn tap_the_defending_players_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_defending_player_controls(g, item.object);
    g.tap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            tap_the_defending_players_creatures,
            "Whenever this creature attacks, tap all creatures defending player controls.",
        ),
        ability(
            cost("{3}{B/G}{B/G}"),
            effects::return_this_card_to_battlefield_tapped,
            "{3}{B/G}{B/G}: Put this card from exile onto the battlefield tapped. Activate only as a sorcery.",
        )
        .from(ZoneKind::Exile)
        .sorcery_speed(),
    ],
    ..oracle::TORRENT_ELEMENTAL
};
