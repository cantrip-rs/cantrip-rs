use cantrip_api::*;
use cantrip_mechanics::{choose, delayed, effects, select, targets};
use cantrip_oracle as oracle;

/// "Exile Kaya or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next
/// upkeep. You lose 2 life" (CR 603.7, 608.2d): which of the two is chosen as this resolves. With a target that is no longer legal none
/// of it happens (CR 608.2b); with no target it is Kaya, if she is still there, and the life is lost anyway.
fn exile_until_your_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let kaya = Some(item.object).filter(|&kaya| g.is_on_battlefield(kaya));
    let mut candidates: Vec<ObjectId> = kaya.into_iter().collect();
    candidates.extend(targets::object(g, item, 0).filter(|&creature| Some(creature) != kaya));
    let chosen = choose::select(g, you, item.object, Purpose::Exile, candidates, select::cards(select::as_many_as_can(1)))?;
    let exiled = g.exile_all(&chosen);
    g.end_sentence();
    delayed::at_your_next_upkeep_about(g, item, 0, &exiled);
    g.end_sentence();
    g.lose_life(you, 2);
    Ok(())
}

fn opponents_discard_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_discards_a_card(g, item)?;
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(0),
            exile_until_your_upkeep,
            "0: Exile Kaya or up to one target creature. Return that card to the battlefield under its owner's control at the beginning of your next upkeep. You lose 2 life.",
        )
        .targets(&[targets::CREATURE.optional()]),
        ability(
            loyalty(-1),
            effects::each_opponent_loses_life_you_gain_life::<2>,
            "\u{2212}1: Each opponent loses 2 life and you gain 2 life.",
        ),
        ability(loyalty(-2), opponents_discard_you_draw, "\u{2212}2: Each opponent discards a card and you draw a card."),
    ],
    delayed: &[delayed_trigger(
        delayed::return_subject_to_battlefield,
        "Return that card to the battlefield under its owner's control at the beginning of your next upkeep.",
    )],
    ..oracle::KAYA_GHOST_ASSASSIN
};
