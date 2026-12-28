use cantrip_api::*;
use cantrip_mechanics::tokens::{self, ZOMBIE_MUTANT};
use cantrip_mechanics::{effects, rad};
use cantrip_oracle as oracle;

fn chapter_one(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    rad::each_player_gets(g, 3);
    Ok(())
}

/// II: X is the rad counters of all players still in the game, counted as the ability resolves (CR 608.2h).
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.state().apnap().map(|p| g.state().player(p).rad()).sum();
    tokens::create(g, item.controller, &ZOMBIE_MUTANT, x)?;
    Ok(())
}

/// III: "each creature you control that's a Zombie or Mutant" (CR 608.2h, 205.3m): each once, one that is both too.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (zombie, mutant) = (words.subtype(Subtype::Zombie), words.subtype(Subtype::Mutant));
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && (c.has_subtype(zombie) || c.has_subtype(mutant))
        })
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} Each player gets three rad counters."),
        chapter(2, chapter_two, "II \u{2014} Create X 2/2 black Zombie Mutant creature tokens, where X is the total number of rad counters among players."),
        chapter(3, chapter_three, "III \u{2014} Put two +1/+1 counters on each creature you control that's a Zombie or Mutant."),
    ],
    ..oracle::VAULT_12_THE_NECROPOLIS
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_MUTANT];
