use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// "You gain life equal to the number of creatures you control plus the number of planeswalkers you control." (CR 608.2h): counted
/// as it resolves, one gain of life; a planeswalker that is also a creature is counted twice (the rulings).
fn gain_life_for_the_pride(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life: i32 = g
        .permanents_of(item.controller)
        .into_iter()
        .map(|id| {
            let types = g.chars(id);
            i32::from(types.is(CardType::Creature)) + i32::from(types.is(CardType::Planeswalker))
        })
        .sum();
    g.gain_life(item.controller, life);
    Ok(())
}

/// "If you have at least 15 life more than your starting life total, exile Ajani and each artifact and creature your opponents
/// control." (CR 608.2c, 103.4): asked only as it resolves, and all of them exiled at once.
fn exile_the_opposition(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if statics::player_life_above_starting_life(g.state(), item.controller) < 15 {
        return Ok(());
    }
    let mut exiled = vec![item.object];
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    for opponent in opponents {
        exiled.extend(g.permanents_of(opponent).into_iter().filter(|&id| {
            let types = g.chars(id);
            types.is(CardType::Artifact) || types.is(CardType::Creature)
        }));
    }
    g.exile_all(&exiled);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            gain_life_for_the_pride,
            "+1: You gain life equal to the number of creatures you control plus the number of planeswalkers you control.",
        ),
        ability(
            loyalty(-2),
            tokens::create_an_ajanis_pridemate,
            "\u{2212}2: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with \"Whenever you gain life, put a +1/+1 counter on this token.\"",
        ),
        ability(
            loyalty(0),
            exile_the_opposition,
            "0: If you have at least 15 life more than your starting life total, exile Ajani and each artifact and creature your opponents control.",
        ),
    ],
    ..oracle::AJANI_STRENGTH_OF_THE_PRIDE
};

pub static EXTRA: &[&CardDef] = &[&tokens::AJANIS_PRIDEMATE];
