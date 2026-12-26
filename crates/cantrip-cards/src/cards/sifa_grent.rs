use cantrip_api::*;
use cantrip_mechanics::{effects, goad, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Each opponent exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana
/// costs." (CR 118.9, 305.1): a land among them still uses the land play of the turn.
fn raid_every_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for opponent in opponents {
        library::exile_top_may_play(g, opponent, 2, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DIES,
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "Whenever a creature dies, target opponent loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::OPPONENT]),
        ability(loyalty(1), goad::goad_targets, "+1: Goad up to two target creatures.").targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-6),
            raid_every_library,
            "\u{2212}6: Each opponent exiles the top two cards of their library. Until end of turn, you may play those cards without paying their mana costs.",
        ),
    ],
    ..oracle::SIFA_GRENT
};
