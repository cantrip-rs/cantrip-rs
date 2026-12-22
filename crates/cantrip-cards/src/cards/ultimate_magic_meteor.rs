use cantrip_api::*;
use cantrip_mechanics::{choose, effects, foretell, select, zone_cast_from};
use cantrip_oracle as oracle;

/// "For each opponent, choose an artifact or land that player controls. Destroy the chosen permanents.": the spell's controller
/// chooses one for each opponent who has one (CR 608.2d), then all of them are destroyed together (CR 701.8). Nothing is targeted.
fn destroy_an_artifact_or_land_of_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for opponent in opponents {
        let theirs: Vec<ObjectId> =
            g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Artifact) || g.chars(id).is(CardType::Land)).collect();
        if !theirs.is_empty() {
            chosen.extend(choose::select(g, you, item.object, Purpose::Destroy, theirs, Selection::new(select::exactly(1)))?);
        }
    }
    g.destroy_all(&chosen);
    Ok(())
}

/// "Ultimate Magic: Meteor deals 7 damage to each creature. If this spell was cast from exile, ...": any cast from exile counts,
/// foretold or not; a copy was not cast (CR 707.10).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, 7);
    if zone_cast_from(g, item.object) == Some(ZoneKind::Exile) {
        destroy_an_artifact_or_land_of_each_opponent(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{5}{R}")),
    ..oracle::ULTIMATE_MAGIC_METEOR
};
