use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers, vote};
use cantrip_oracle as oracle;

/// "Starting with you, each player votes for profit or security. You create a number of Treasure tokens equal to twice the number of
/// profit votes. Put a number of +1/+1 counters on each creature you control equal to the number of security votes." (CR 701.38,
/// 111.10a, 122.1): the creatures are the ones you control once the Treasures are made (CR 608.2c).
fn vote_for_profit_or_security(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [profit, security] = vote::for_options::<2>(g, item, &CARD)?.map(|votes| votes.len());
    tokens::create(g, item.controller, &tokens::TREASURE, 2 * profit as u32)?;
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, security as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        vote_for_profit_or_security,
        "Whenever Emissary Green attacks, starting with you, each player votes for profit or security. You create a number of Treasure tokens equal to twice the number of profit votes. Put a number of +1/+1 counters on each creature you control equal to the number of security votes.",
    )],
    labels: &["profit", "security"],
    ..oracle::EMISSARY_GREEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
