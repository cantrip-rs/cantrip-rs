use cantrip_api::*;
use cantrip_mechanics::{class, effects, history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you lose life for the first time each turn" (CR 119.3, 603.2): life was lost, and none was before it this turn, a loss
/// from before the Class was level 2 included. Several losses at one time are one first time (`Trigger::for_the_first_time`).
fn you_lose_life_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LifeChange { player, delta, .. } if *delta < 0 && *player == me.controller && q.history().life_lost(me.controller) == 0 => Fired::PLAIN,
        _ => None,
    }
}

/// "If a modified creature died under your control this turn" (CR 603.4, 700.4, 700.9): judged as it last existed on the battlefield
/// (CR 608.2h), its controller then included.
fn a_modified_creature_died_under_your_control(q: &dyn Query, asker: &Asker) -> bool {
    history::creatures_died_this_turn_that(q, Some(asker.controller), |known| known.modified) > 0
}

/// "Create a 2/1 white and black Inkling creature token with flying" (CR 111.2).
fn an_inkling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INKLING_2_1, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, an_inkling, "When this Class enters, create a 2/1 white and black Inkling creature token with flying."),
        class::level_two("{1}{B}", "{1}{B}: Level 2"),
        triggered(
            when_asked(EventMask::LIFE_CHANGE, you_lose_life_for_the_first_time_each_turn).for_the_first_time(),
            effects::plus_one_counter_on_target,
            "Whenever you lose life for the first time each turn, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .only_if(class::level_at_least::<2>),
        class::level_three("{2}{B}", "{2}{B}: Level 3"),
        triggered(
            triggers::EACH_END_STEP,
            an_inkling,
            "At the beginning of each end step, if a modified creature died under your control this turn, create a 2/1 white and black Inkling creature token with flying.",
        )
        .condition(a_modified_creature_died_under_your_control)
        .only_if(class::level_at_least::<3>),
    ],
    ..oracle::INTERMEDIATE_CHIROGRAPHY
};

pub static EXTRA: &[&CardDef] = &[&tokens::INKLING_2_1];
