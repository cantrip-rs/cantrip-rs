use cantrip_api::*;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control ten or more Treasures" (CR 603.4): an intervening "if", checked when the upkeep begins and again as the
/// ability resolves. Treasures count whether or not they are tokens (CR 205.3g: Treasure is an artifact type).
fn you_control_ten_or_more_treasures(q: &dyn Query, me: &Asker) -> bool {
    tokens::treasures_controlled(q, me.controller).len() >= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_AN_OPPONENT_CONTROLS_DIES,
            tokens::create_a_treasure,
            "Whenever a creature an opponent controls dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "At the beginning of your upkeep, if you control ten or more Treasures, you win the game.",
        )
        .condition(you_control_ten_or_more_treasures),
    ],
    ..oracle::REVEL_IN_RICHES
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
