use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers, vote};
use cantrip_oracle as oracle;

/// "Starting with you, each player votes for strength or numbers. Put a +1/+1 counter on this creature for each strength vote
/// and create a 1/1 white Soldier creature token for each numbers vote." (CR 701.38a, 701.38b, 122.1, 701.7a): the counters
/// first, then the tokens (the ruling). With this creature gone, no counters but still the tokens.
fn strength_or_numbers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [strength, numbers] = vote::for_options::<2>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    g.add_counters(item.object, CounterKind::PlusOne, strength as i32);
    tokens::create(g, item.controller, &tokens::SOLDIER, numbers)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        strength_or_numbers,
        "Council's dilemma — When this creature enters, starting with you, each player votes for strength or numbers. Put a +1/+1 counter on this creature for each strength vote and create a 1/1 white Soldier creature token for each numbers vote.",
    )],
    labels: &["strength", "numbers"],
    ..oracle::LIEUTENANTS_OF_THE_GUARD
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
