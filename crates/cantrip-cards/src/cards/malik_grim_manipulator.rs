use cantrip_api::*;
use cantrip_mechanics::triggers::{AN_OPPONENT_SACRIFICES_A_CREATURE, THIS_ENTERS};
use cantrip_mechanics::{choose, players, select, targets, tokens};
use cantrip_oracle as oracle;

/// "When Malik, Grim Manipulator enters, you and target opponent each secretly choose a creature that player controls. Then those
/// choices are revealed, and that player sacrifices those creatures" (CR 101.4, 608.2d, 701.21a): the two choose in turn order,
/// neither told what the other chose until both have (`players::each_in_secret`), and the opponent then sacrifices both creatures
/// together, or the one that both chose. Choosing is not sacrificing: a creature that can't be sacrificed may be chosen, and stays.
fn both_choose_and_the_opponent_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let choosers: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || p == opponent).collect();
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_secret(g, &choosers, |g, chooser| {
        let choice = choose::select(g, chooser, item.object, Purpose::Choose, creatures.clone(), select::creature_permanents(select::exactly(1)))?;
        for creature in choice {
            if !chosen.contains(&creature) {
                chosen.push(creature);
            }
        }
        Ok(())
    })?;
    g.sacrifice(opponent, &chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            both_choose_and_the_opponent_sacrifices,
            "When Malik, Grim Manipulator enters, you and target opponent each secretly choose a creature that player controls. Then those choices are revealed, and that player sacrifices those creatures.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            AN_OPPONENT_SACRIFICES_A_CREATURE,
            tokens::create_a_treasure,
            "Whenever an opponent sacrifices a creature, you create a Treasure token.",
        ),
    ],
    ..oracle::MALIK_GRIM_MANIPULATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
