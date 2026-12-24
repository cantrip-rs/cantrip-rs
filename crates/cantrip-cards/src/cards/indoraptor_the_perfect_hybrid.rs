use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::BLOODTHIRST_X, effects, library, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Choose an opponent at random. Indoraptor deals damage equal to its power to that player unless they sacrifice a nontoken creature
/// of their choice" (CR 118.12, 701.21a, 608.2c-d): the player may sacrifice one, or none; one who can't, or won't, is dealt the
/// damage. The power is Indoraptor's as the damage is dealt, or as it last existed on the battlefield (CR 608.2h), a negative one
/// dealing none (CR 107.1b).
fn a_random_opponent_sacrifices_or_is_dealt_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let Some(player) = library::random_of(g, &opponents) else { return Ok(()) };
    let nontoken_creature = select::nontoken_creature_permanents(select::up_to(1));
    if effects::may_sacrifice(g, player, item.object, nontoken_creature)?.is_empty() {
        let power = targets::power_or_last_known(g, item.object).max(0) as u32;
        g.damage(item.object, Target::Player(player), power);
    }
    Ok(())
}

/// Menace is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        BLOODTHIRST_X,
        triggered(
            triggers::THIS_TAKES_DAMAGE,
            a_random_opponent_sacrifices_or_is_dealt_its_power,
            "Enrage \u{2014} Whenever Indoraptor is dealt damage, choose an opponent at random. Indoraptor deals damage equal to its power to that player unless they sacrifice a nontoken creature of their choice.",
        ),
    ],
    ..oracle::INDORAPTOR_THE_PERFECT_HYBRID
};
