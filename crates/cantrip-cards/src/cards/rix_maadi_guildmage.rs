use cantrip_api::*;
use cantrip_mechanics::{effects, history::lost_life_this_turn, targets};
use cantrip_oracle as oracle;

/// "Target player who lost life this turn" (CR 115.1, 119.3): judged as the target is chosen and again on resolution, whatever the
/// player gained since. Damage dealt to a player is life lost too (CR 120.3a).
fn player_who_lost_life_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(p) if lost_life_this_turn(q, p))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}{R}"), effects::target_creature_gets::<-1, -1>, "{B}{R}: Target blocking creature gets -1/-1 until end of turn.")
            .targets(&[targets::BLOCKING_CREATURE]),
        ability(cost("{B}{R}"), effects::target_player_loses_life::<1>, "{B}{R}: Target player who lost life this turn loses 1 life.")
            .targets(&[target(player_who_lost_life_this_turn)]),
    ],
    ..oracle::RIX_MAADI_GUILDMAGE
};
