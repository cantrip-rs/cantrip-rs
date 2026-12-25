use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// Whether the triggered ability put on the stack as `serial` is `player`'s and had a mode (CR 603.3c, 700.2b) or a target (CR
/// 603.3d) chosen at random as it was put there. A copy of it (CR 707.10) had nothing chosen at random.
fn chosen_at_random_for(q: &dyn Query, serial: u32, player: PlayerId) -> bool {
    let state = q.state();
    let Some(item) = state.stack.iter().find(|i| i.serial == serial && i.controller == player) else { return false };
    q.triggered_ability(item.ability).is_some_and(|t| {
        t.modal.is_some_and(|m| m.at_random)
            || t.targets.iter().enumerate().any(|(slot, spec)| spec.at_random && state.spec_of(item).contains(&(slot as u8)))
    })
}

/// Each happening triggers it once, however many cards, coins or dice are in it (CR 603.2c).
fn you_left_it_to_chance(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, at_random: true, .. } | Event::CoinFlipped { player, .. } | Event::DieRolled { player, .. } if *player == me.controller => Fired::PLAIN,
        Event::TriggerOnStack { serial: Some(serial), .. } if chosen_at_random_for(q, *serial, me.controller) => Fired::PLAIN,
        _ => None,
    }
}

fn counter_and_a_tapped_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::DISCARDED.0 | EventMask::COIN_FLIPPED.0 | EventMask::DIE_ROLLED.0 | EventMask::TRIGGER_ON_STACK.0), you_left_it_to_chance),
        counter_and_a_tapped_treasure,
        "Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or more coins, or roll one or more dice, put a +1/+1 counter on Chira and create a tapped Treasure token.")
        .once_per_batch()],
    ..oracle::CHIRA_ALL_IN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
