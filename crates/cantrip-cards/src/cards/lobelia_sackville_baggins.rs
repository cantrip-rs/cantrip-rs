use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Creature cards in an opponent's graveyard that were put there from the battlefield this turn" (CR 115.1, 400.7): the card is
/// the object that move made, so a creature that died on an earlier turn, or left the graveyard since, is no target.
fn creature_card_of_an_opponent_put_there_from_the_battlefield_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_an_opponents_graveyard(q, asker, t)
        && targets::card_in_graveyard(q, t, &[CardType::Creature])
        && history::was_put_there_from_battlefield_this_turn(q, t)
}

/// "Exile target creature card ..., then create X Treasure tokens, where X is the exiled card's power" (CR 701.13a, 608.2h, 111.10a):
/// the card's power is read while it is still in the graveyard, the public zone the effect expects it in (CR 608.2h), before it
/// is exiled. Nothing happens if the target is no longer legal (CR 608.2b), and a power of 0 makes no Treasure.
fn exile_it_then_make_treasures_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, card);
    effects::exile_first_target(g, item)?;
    if power > 0 {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, power as u32, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_it_then_make_treasures_equal_to_its_power,
        "When Lobelia enters, exile target creature card from an opponent's graveyard that was put there from the battlefield this turn, then create X Treasure tokens, where X is the exiled card's power.",
    )
    .targets(&[target(creature_card_of_an_opponent_put_there_from_the_battlefield_this_turn)])],
    ..oracle::LOBELIA_SACKVILLE_BAGGINS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
