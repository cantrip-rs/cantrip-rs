use cantrip_api::*;
use cantrip_mechanics::{chosen_to_sacrifice, effects, history, players, tokens, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeOrTheyCreateAZombie",
    "sacrifice a creature?",
    "Otherwise its controller creates a 2/2 Zombie",
    "Sacrifice a creature",
    "Don't sacrifice",
);

fn return_to_hand_and_venture(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_this_to_hand(g, item)?;
    effects::venture_into_the_dungeon(g, item)
}

/// "For each opponent, you create a Zombie unless that player sacrifices a creature of their choice" (CR 101.4, 608.2d): each
/// opponent in turn order chooses, then the creatures are sacrificed and the tokens created together.
fn a_zombie_for_each_opponent_unless_they_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let mut chosen = Vec::new();
    let mut zombies = 0;
    players::each_in_turn(g, &opponents, |g, player| {
        let theirs: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.can_sacrifice(player, id)).collect();
        if theirs.is_empty() || !effects::ask_may(g, player, item.object, Purpose::Ask(&SACRIFICE))? {
            zombies += 1;
        } else {
            chosen.extend(chosen_to_sacrifice(g, player, item.object, 1, theirs)?.into_iter().map(|permanent| Together::Sacrifice { player, permanent }));
        }
        Ok(())
    })?;
    if zombies > 0 {
        chosen.push(Together::CreateTokens { token: &tokens::ZOMBIE, player: you, count: zombies });
    }
    g.together(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            return_to_hand_and_venture,
            "When Acererak enters, if you haven't completed Tomb of Annihilation, return Acererak to its owner's hand and venture into the dungeon.",
        )
        .condition(|q, asker| !history::completed_the_dungeon(q, asker.controller, "Tomb of Annihilation")),
        triggered(
            triggers::THIS_ATTACKS,
            a_zombie_for_each_opponent_unless_they_sacrifice,
            "Whenever Acererak attacks, for each opponent, you create a 2/2 black Zombie creature token unless that player sacrifices a creature of their choice.",
        ),
    ],
    ..oracle::ACERERAK_THE_ARCHLICH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
