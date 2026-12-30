use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, statics::plus_pt, triggers};
use cantrip_oracle as oracle;

/// "Any opponent may sacrifice a creature of their choice. If no one does, transform this creature" (CR 101.4, 608.2c, 701.21a, 701.27a):
/// each opponent in turn order chooses one of the creatures they can sacrifice or none, knowing the choices before theirs, and then all
/// the chosen creatures are sacrificed together (ruling 2021-11-19).
fn any_opponent_may_sacrifice_or_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != item.controller).collect();
    let mut sacrifices: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let creatures = choose::creatures_of(g, opponent).into_iter().filter(|&id| g.can_sacrifice(opponent, id)).collect();
        let rule = select::creature_permanents(select::up_to(1));
        let chosen = choose::select(g, opponent, item.object, Purpose::Sacrifice, creatures, rule)?;
        sacrifices.extend(chosen.into_iter().map(|creature| (opponent, creature)));
        Ok(())
    })?;
    let sacrificed = g.sacrifice_each(&sacrifices);
    g.end_sentence();
    if sacrificed.is_empty() {
        effects::transform_self(g, item)?;
    }
    Ok(())
}

/// "This creature gets +2/+0 as long as an opponent controls a Human" (CR 604.1, 613.4c). "Human" is read through this
/// creature's own words (CR 612.2).
fn itself_while_an_opponent_controls_a_human(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let human = q.words(source).subtype(Subtype::Human);
    source == affected
        && q.state().opponents(q.controller(source)).any(|opponent| {
            q.state().battlefield().iter().any(|&id| q.controller(id) == opponent && q.chars(id).has_subtype(human))
        })
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_an_opponent_controls_a_human,
        plus_pt::<2, 0>,
        "This creature gets +2/+0 as long as an opponent controls a Human.",
    )],
    ..oracle::MALICIOUS_INVADER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        any_opponent_may_sacrifice_or_transform,
        "At the beginning of your upkeep, any opponent may sacrifice a creature of their choice. If no one does, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::INNOCENT_TRAVELER
};
