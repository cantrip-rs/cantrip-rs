use cantrip_api::*;
use cantrip_mechanics::effects::may_put_a_minus_one_counter_on_target;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 green Snake creature token with deathtouch (CR 111.4). Hapatra makes it.
pub static SNAKE_GREEN_DEATHTOUCH: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    ..tokens::SNAKE_DEATHTOUCH
};

/// "Create a 1/1 green Snake creature token with deathtouch." (CR 111.1)
fn create_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SNAKE_GREEN_DEATHTOUCH, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            may_put_a_minus_one_counter_on_target,
            "Whenever Hapatra deals combat damage to a player, you may put a -1/-1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
        triggered(
            triggers::YOU_PUT_MINUS_ONE_COUNTERS_ON_A_CREATURE,
            create_a_snake,
            "Whenever you put one or more -1/-1 counters on a creature, create a 1/1 green Snake creature token with deathtouch.",
        ),
    ],
    ..oracle::HAPATRA_VIZIER_OF_POISONS
};

pub static EXTRA: &[&CardDef] = &[&SNAKE_GREEN_DEATHTOUCH];
