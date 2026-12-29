use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "Shellshock deals X damage to each of those creatures. You create a Mutagen token for each creature dealt damage this way." (CR
/// 107.3a, 120.2, 608.2b, 111.10): the targets still legal are dealt it at once, and one whose damage was all prevented, or an X of 0,
/// was dealt none and makes no token.
fn damage_each_and_make_mutagen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(item.x);
    let damage: Vec<(ObjectId, Target, u32)> = targets::legal_objects(g, item).into_iter().map(|id| (item.object, Target::Object(id), x)).collect();
    let hurt = g.damage_together(&damage).into_iter().filter(|&dealt| dealt > 0).count() as u32;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::MUTAGEN, hurt)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], damage_each_and_make_mutagen), ..oracle::SHELLSHOCK };

pub static EXTRA: &[&CardDef] = &[&tokens::MUTAGEN];
