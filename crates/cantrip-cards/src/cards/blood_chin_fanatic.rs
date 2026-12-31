use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Another Warrior creature" (CR 109.1, 205.3m): a creature other than the source with the Warrior creature type, the type read
/// through the source's text (CR 612.2). Only the other creatures are legal sacrifices.
fn another_warrior_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source
        && q.chars(id).is(CardType::Creature)
        && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Warrior))
}

/// "Target player loses X life and you gain X life, where X is the sacrificed creature's power" (CR 119.3, 608.2h): the power the
/// sacrificed creature last had on the battlefield (`Query::cost_objects`); a nonpositive power changes no life (CR 107.1b). Nothing
/// happens when the target is no longer legal (CR 608.2b).
fn target_player_loses_sacrificed_power_you_gain_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let x = g.cost_objects(item).first().and_then(|&creature| g.chars(creature).power).unwrap_or(0).max(0);
    g.lose_life(player, x);
    g.gain_life(item.controller, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}").and(sacrifice(1, another_warrior_creature)),
        target_player_loses_sacrificed_power_you_gain_it,
        "{1}{B}, Sacrifice another Warrior creature: Target player loses X life and you gain X life, where X is the sacrificed creature's power.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BLOOD_CHIN_FANATIC
};
