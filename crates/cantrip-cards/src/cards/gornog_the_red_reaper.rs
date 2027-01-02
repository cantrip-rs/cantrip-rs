use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets, triggers};
use cantrip_oracle as oracle;

const ATTACKING_WARRIORS: &str = "Attacking Warriors you control get +X/+0, where X is the number of Cowards your opponents control.";

/// "Cowards can't block Warriors." (CR 509.1b): of every possible block, the types read through the words of the text (CR 612.2).
/// A block already made stands (the ruling, 2024-11-08).
fn cowards_cant_block_warriors(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    let words = q.words(source);
    !(q.chars(blocker).has_subtype(words.subtype(Subtype::Coward)) && q.chars(attacker).has_subtype(words.subtype(Subtype::Warrior)))
}

/// "Becomes a Coward" (CR 205.1a, 611.2a): its creature types are replaced, with no duration (the ruling, 2024-11-08).
fn becomes_a_coward(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let coward = g.words(item.object).subtype(Subtype::Coward);
    g.add_effect(item.object, creature, EffectKind::SetCreatureType(coward), Duration::Indefinite);
    Ok(())
}

/// "+X/+0, where X is the number of Cowards your opponents control." (CR 613.4c): asked as characteristics are computed.
fn plus_x_for_their_cowards(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let coward = view.words(source).subtype(Subtype::Coward);
    let state = view.state();
    let you = state.obj(source).controller;
    let cowards = state
        .battlefield()
        .iter()
        .filter(|&&id| state.opponents(you).any(|p| p == view.controller(id)) && view.chars(id).has_subtype(coward))
        .count() as i32;
    chars.power = chars.power.map(|p| p + cowards);
}

pub static CARD: CardDef = CardDef {
    block_rules: &[cowards_cant_block_warriors],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::one_or_more_of_subtype_you_control_attack_a_player::<{ lands::sub(Subtype::Warrior) }>),
        becomes_a_coward,
        "Whenever one or more Warriors you control attack a player, target creature that player controls becomes a Coward.",
    )
    .once_per_batch()
    .batch_by_data()
    .targets(&[target(targets::creature_that_player_controls)])],
    statics: &[static_ability(
        Layer::PtModify,
        statics::attacking_of_subtype_you_control::<{ lands::sub(Subtype::Warrior) }>,
        plus_x_for_their_cowards,
        ATTACKING_WARRIORS,
    )],
    ..oracle::GORNOG_THE_RED_REAPER
};
