use cantrip_api::*;
use cantrip_mechanics::{choose, tokens};
use cantrip_oracle as oracle;

/// A 4/4 green Phyrexian Beast creature token (CR 111.4).
pub static PHYREXIAN_BEAST: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Phyrexian Beast)
};

/// "For each creature your opponents control, create a 4/4 green Phyrexian Beast creature token. Each of those tokens fights a different
/// one of those creatures." (CR 111.1, 701.14a, 608.2d): the controller chooses which token fights which creature, those of one side
/// with none left to fight don't, and all the fights happen at the same time (the rulings of 2015-11-04). Asked for each of the
/// fewer - the creatures, unless an effect made fewer tokens - and of that permanent, which the prompt names.
fn beasts_fight_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let creatures: Vec<ObjectId> =
        opponents.into_iter().flat_map(|opponent| g.permanents_of(opponent)).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let mut beasts = tokens::create(g, you, &PHYREXIAN_BEAST, creatures.len() as u32)?;
    // A token created beside them that is no creature, Peregrin Took's Food, can't fight, so it can't be chosen to (CR 701.14b, 608.2d).
    beasts.retain(|&id| g.chars(id).is(CardType::Creature));
    let (fewer, mut more) = if beasts.len() < creatures.len() { (beasts, creatures) } else { (creatures, beasts) };
    let mut pairs = Vec::with_capacity(fewer.len());
    for one in fewer {
        let other = match *more {
            [only] => only,
            _ => {
                let candidates = more.iter().copied().map(Target::Object).collect();
                let Some(Target::Object(chosen)) = choose::one_target(g, you, one, candidates, "Choose what this fights")? else { break };
                chosen
            }
        };
        more.retain(|&id| id != other);
        pairs.push((one, other));
    }
    g.fight_together(&pairs);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], beasts_fight_them), ..oracle::EZURIS_PREDATION };

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_BEAST];
