use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "If no creatures died this turn" (CR 603.4, 700.4): asked as the end step begins, and again as the ability resolves.
fn no_creatures_died_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::a_creature_died_this_turn(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_PLAYERS_END_STEP,
            |g, item| effects::damage_that_player(g, item, 4),
            "At the beginning of each player's end step, if no creatures died this turn, this creature deals 4 damage to that player.",
        )
        .condition(no_creatures_died_this_turn),
        ability(cost("{1}{B}").and(sacrifice(1, targets::filters::creature)), effects::gain_life_amount::<4>, "{1}{B}, Sacrifice a creature: You gain 4 life."),
    ],
    ..oracle::TITAN_HUNTER
};
