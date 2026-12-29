use cantrip_api::*;
use cantrip_mechanics::{history, targets, tokens};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::UP_TO_ONE_CREATURE_OF_EACH_OPPONENT.labelled("Creature {player} controls");

/// "Shellshock deals X damage to each of those creatures. You create a Mutagen token for each creature dealt damage this way." (CR
/// 107.3a, 120.2, 608.2b, 111.10): the targets still legal are dealt it at once. The creatures dealt damage are those the damage events
/// name: one whose damage was all prevented, or an X of 0, was dealt none and makes no token, and one that a redirection had dealt some of
/// it (CR 614.9) makes one too.
fn damage_each_and_make_mutagen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(item.x);
    let damage: Vec<(ObjectId, Target, u32)> = targets::legal_objects(g, item).into_iter().map(|id| (item.object, Target::Object(id), x)).collect();
    let before = g.history().head() as usize;
    g.damage_together(&damage);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    let hurt = dealt.into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as u32;
    g.end_sentence();
    tokens::create(g, item.controller, &tokens::MUTAGEN, hurt)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], damage_each_and_make_mutagen), ..oracle::SHELLSHOCK };

pub static EXTRA: &[&CardDef] = &[&tokens::MUTAGEN];
