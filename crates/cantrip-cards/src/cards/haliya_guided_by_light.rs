use cantrip_api::*;
use cantrip_mechanics::triggers::{self, YOUR_END_STEP};
use cantrip_mechanics::warp;
use cantrip_oracle as oracle;

/// You gain 1 life.
fn gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Draw a card if you've gained 3 or more life this turn": not an intervening "if" (CR 603.4), so it is asked only as the
/// ability resolves, of the history.
fn draw_if_gained_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().life_gained(item.controller) >= 3 {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever Haliya or another creature or artifact you control enters" (CR 603.6a, 700.7): Haliya whatever it is as it
        // enters, or a creature or artifact entering under your control; an artifact creature is one event and triggers once.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
            gain,
            "Whenever Haliya or another creature or artifact you control enters, you gain 1 life.",
        ),
        triggered(YOUR_END_STEP, draw_if_gained_three, "At the beginning of your end step, draw a card if you've gained 3 or more life this turn."),
    ],
    ways: &[warp::way(mana("{W}"), "Warp {W}")],
    end_step_riders: warp::RIDERS,
    delayed: &[warp::EXILE],
    ..oracle::HALIYA_GUIDED_BY_LIGHT
};
