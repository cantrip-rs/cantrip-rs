use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, triggers};
use cantrip_oracle as oracle;

const REMOVE: Question = Question::new(
    "RemoveALoyaltyCounterFromEach",
    "choose permanents to remove a loyalty counter from",
    "Exile that many cards from the top of your library; you may play them this turn",
    "Remove",
    "Remove none",
);

/// The planeswalkers you control, the source included while it is one (CR 608.2h).
fn planeswalkers_you_control(g: &dyn Game, you: PlayerId) -> u32 {
    g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Planeswalker)).count() as u32
}

/// "At the beginning of your end step, Chandra deals X damage to each opponent, where X is the number of planeswalkers you
/// control." (CR 608.2h, 120.3): counted as this resolves.
fn damage_each_opponent_per_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = planeswalkers_you_control(g, item.controller);
    effects::damage_each_opponent(g, item, x);
    Ok(())
}

/// "+1: Add {R} for each planeswalker you control." (CR 606, 605.1a): a loyalty ability, no mana ability.
fn add_red_per_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = planeswalkers_you_control(g, item.controller);
    g.add_mana(item.controller, Mana::R, x);
    Ok(())
}

/// "0: Remove a loyalty counter from each of any number of permanents you control. Exile that many cards from the top of
/// your library. You may play them this turn." (CR 608.2d, 122.1, 305.2): any permanent with a loyalty counter, planeswalker
/// or not; the cards are played under the ordinary timing and land-play rules (the ruling).
fn remove_loyalty_then_exile_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let with_loyalty: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).counters(CounterKind::Loyalty) > 0).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Ask(&REMOVE), with_loyalty, select::cards(select::ANY_NUMBER).called("permanent"))?;
    let mut removed = 0;
    for permanent in chosen {
        removed += g.remove_counters(permanent, CounterKind::Loyalty, 1);
    }
    g.end_sentence();
    library::exile_top_play_this_turn(g, you, removed as usize);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            damage_each_opponent_per_planeswalker,
            "At the beginning of your end step, Chandra deals X damage to each opponent, where X is the number of planeswalkers you control.",
        ),
        ability(loyalty(1), add_red_per_planeswalker, "+1: Add {R} for each planeswalker you control."),
        ability(
            loyalty(0),
            remove_loyalty_then_exile_to_play,
            "0: Remove a loyalty counter from each of any number of permanents you control. Exile that many cards from the top of your library. You may play them this turn.",
        ),
    ],
    ..oracle::CHANDRA_LEGACY_OF_FIRE
};
