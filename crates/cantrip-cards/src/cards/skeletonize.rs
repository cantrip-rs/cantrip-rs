use cantrip_api::*;
use cantrip_mechanics::{damage_target, delayed, history, regenerate, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Skeleton creature token with "{B}: Regenerate this token." Its name and subtype come from the token's
/// creation (CR 111.4); the ability and colour are its printed characteristics.
pub static SKELETON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this token.")],
    text: "{B}: Regenerate this token.",
    ..token!(Skeleton)
};

/// "A creature dealt damage this way" is one the damage was really dealt to (CR 615.6): none if it was all prevented, and another
/// creature if it was redirected. It is watched until the turn ends (CR 603.7b); damage kills only after the spell has resolved
/// (CR 704.3).
fn three_damage_and_watch_the_creature_dealt_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_target(g, item, 0, 3);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    for creature in dealt {
        if g.chars(creature).is(CardType::Creature) {
            delayed::this_turn_watching(g, item, creature);
        }
    }
    Ok(())
}

/// "When a creature dealt damage this way dies this turn, create a 1/1 black Skeleton creature token with '{B}: Regenerate
/// this token.'" (CR 603.7, 111.1) The token is made under the spell's controller.
fn create_a_skeleton(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SKELETON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], three_damage_and_watch_the_creature_dealt_it),
    delayed: &[triggered(
        triggers::THIS_DIES,
        create_a_skeleton,
        "When a creature dealt damage this way dies this turn, create a 1/1 black Skeleton creature token with \"{B}: Regenerate this token.\"",
    )],
    ..oracle::SKELETONIZE
};

pub static EXTRA: &[&CardDef] = &[&SKELETON];
