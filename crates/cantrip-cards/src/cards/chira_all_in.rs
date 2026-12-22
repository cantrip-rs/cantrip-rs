use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// Each happening triggers it once, however many cards, coins or dice are in it (CR 603.2c). No card yet has a player select
/// targets or choose modes at random, so nothing is listened for there.
fn you_left_it_to_chance(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Discarded { player, at_random: true, .. } | Event::CoinFlipped { player, .. } | Event::DieRolled { player, .. } if *player == me.controller => Fired::PLAIN,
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
        when_asked(EventMask(EventMask::DISCARDED.0 | EventMask::COIN_FLIPPED.0 | EventMask::DIE_ROLLED.0), you_left_it_to_chance),
        counter_and_a_tapped_treasure,
        "Whenever you discard one or more cards at random, select one or more targets at random, choose one or more modes at random, flip one or more coins, or roll one or more dice, put a +1/+1 counter on Chira and create a tapped Treasure token.")
        .once_per_batch()],
    ..oracle::CHIRA_ALL_IN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
