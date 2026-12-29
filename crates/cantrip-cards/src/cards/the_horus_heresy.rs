use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{choose, effects, players, select};
use cantrip_oracle as oracle;

/// "Target nonlegendary creature that player controls" (CR 115.1, 205.4a), the player being the opponent the slot is for.
fn nonlegendary_creature_the_slots_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id)
        if targets::controlled_by_slot_opponent(q, id) && filters::creature(q, asker, id) && !q.chars(id).supertypes.legendary)
}

/// "For each opponent, ... up to one target nonlegendary creature that player controls" (CR 601.2c): one slot for each opponent.
const FOR_EACH_OPPONENT: TargetSpec = target(nonlegendary_creature_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Nonlegendary creature {player} controls to gain control of");

/// I (CR 611.2b, 613.1b): the targets still legal change hands at once, for as long as the Saga stays; one that has already left
/// gives control for no time at all.
fn gain_control_of_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// II (CR 108.3, 121.2, 608.2h): the creatures are counted as the chapter resolves, whatever gave you control of them.
fn draw_for_each_creature_you_dont_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = g.permanents_of(you).into_iter().filter(|&id| g.obj(id).owner != you && g.chars(id).is(CardType::Creature)).count();
    g.draw(you, count as u32);
    Ok(())
}

/// III (CR 101.4, 608.2d, 701.8a): in turn order from you, each player chooses any one creature, one that was chosen before too, and
/// knows what was chosen before. Nothing is targeted. All that were chosen are destroyed at once.
fn each_player_chooses_a_creature_to_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let one = select::cards(select::exactly(1)).called("creature");
        for id in choose::select(g, player, item.object, Purpose::Destroy, creatures.clone(), one)? {
            if !chosen.contains(&id) {
                chosen.push(id);
            }
        }
        Ok(())
    })?;
    g.end_sentence();
    g.destroy_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            gain_control_of_them,
            "I \u{2014} For each opponent, gain control of up to one target nonlegendary creature that player controls for as long as this Saga remains on the battlefield.",
        )
        .targets(&[FOR_EACH_OPPONENT]),
        chapter(2, draw_for_each_creature_you_dont_own, "II \u{2014} Draw a card for each creature you control but don't own."),
        chapter(
            3,
            each_player_chooses_a_creature_to_destroy,
            "III \u{2014} Starting with you, each player chooses a creature. Destroy each creature chosen this way.",
        ),
    ],
    ..oracle::THE_HORUS_HERESY
};
