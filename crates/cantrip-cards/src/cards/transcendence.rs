use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "When you have 20 or more life": a state trigger (CR 603.8).
fn you_have_20_or_more_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life >= 20
}

/// "You gain 2 life for each 1 life you lost." (CR 119.3): the trigger's `data[0]` is the life lost.
fn gain_twice_the_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 2 * item.data[0] as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    loss_rules: &[statics::you_cant_lose_from_life],
    abilities: &[
        state_triggered(you_have_20_or_more_life, effects::you_lose_the_game, "When you have 20 or more life, you lose the game."),
        triggered(triggers::YOU_LOSE_LIFE, gain_twice_the_life_lost, "Whenever you lose life, you gain 2 life for each 1 life you lost."),
    ],
    ..oracle::TRANSCENDENCE
};
