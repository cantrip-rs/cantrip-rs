use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, targets, tokens, top_of_library, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Exile the top four cards of your library, then roll a d20. 1—9 | You may put a land card from among those cards onto the
/// battlefield. 10—19 | Create a 2/2 green Wolf creature token, then put a +1/+1 counter on it for each creature card among those
/// cards. 20 | Put all permanent cards exiled with this enchantment onto the battlefield, then sacrifice it." (CR 706.3, 607.2a):
/// "those cards" are the four just exiled, "exiled with this enchantment" those of every upkeep, still in exile (CR 400.7).
fn exile_four_then_roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 4);
    let exiled = g.exile_with(&top, g.linked(item), false);
    match g.roll_die(you, 20).result {
        1..=9 => {
            let cards = library::still_exiled(g, &exiled);
            let land = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, select::land_cards(select::up_to(1)))?;
            if let Some(&land) = land.first() {
                g.put_onto_battlefield(land, you, false)?;
            }
        }
        10..=19 => {
            let creatures = library::still_exiled(g, &exiled).into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).count();
            for wolf in tokens::create(g, you, &tokens::WOLF, 1)? {
                g.add_counters(wolf, CounterKind::PlusOne, creatures as i32);
            }
        }
        20 => {
            let cards = g.exiled_with(g.linked(item)).into_iter().filter(|&card| targets::is_permanent_card(&g.chars(card)));
            let entering: Vec<(ObjectId, PlayerId)> = cards.map(|card| (card, you)).collect();
            g.put_all_onto_battlefield(&entering)?;
            effects::sacrifice_self(g, item)?;
        }
        _ => {}
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        exile_four_then_roll,
        "At the beginning of your upkeep, exile the top four cards of your library, then roll a d20.\n1\u{2014}9 | You may put a land card from among those cards onto the battlefield.\n10\u{2014}19 | Create a 2/2 green Wolf creature token, then put a +1/+1 counter on it for each creature card among those cards.\n20 | Put all permanent cards exiled with this enchantment onto the battlefield, then sacrifice it.",
    )],
    ..oracle::JOURNEY_TO_THE_LOST_CITY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
