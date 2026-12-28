use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// The slot for one opponent of "for each opponent, destroy up to one target nonartifact creature that player controls" (CR 601.2c,
/// 115.1d): a creature that opponent controls which is not an artifact. The core makes one slot per opponent
/// (`TargetSpec::EACH_OPPONENT`) and says which one this is.
fn nonartifact_creature_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && q.chars(id).is(CardType::Creature) && !q.chars(id).is(CardType::Artifact))
}

/// "For each opponent, destroy up to one target nonartifact creature that player controls" (CR 115.1d): one slot per opponent,
/// each with its own "up to one", so a slot with no creature to pick is simply left empty.
const UP_TO_ONE_NONARTIFACT_CREATURE_OF_EACH_OPPONENT: TargetSpec = target(nonartifact_creature_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Nonartifact creature {player} controls to destroy");

/// "For each opponent, you create a 2/2 colorless Robot Villain artifact creature token" (CR 111.1): one token for each opponent
/// you have as the chapter resolves, all made together as one event (CR 101.4).
fn robot_villain_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::ROBOT_VILLAIN, count)?;
    Ok(())
}

fn is_artifact_creature(q: &dyn Query, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature)
}

/// "Artifact creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on each of them." (CR 611.2c, 122.1,
/// 608.2): the artifact creatures its controller controls as it resolves form one set; each gains deathtouch until end of turn,
/// and each then gets the counter. None that enters later gain anything.
fn artifact_creatures_gain_deathtouch_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| is_artifact_creature(&*g, id)).collect();
    instruction(g, |g| {
        for &id in &creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Deathtouch])), Duration::EndOfTurn);
        }
    });
    g.end_sentence();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            effects::destroy_each_target,
            "I \u{2014} For each opponent, destroy up to one target nonartifact creature that player controls.",
        )
        .targets(&[UP_TO_ONE_NONARTIFACT_CREATURE_OF_EACH_OPPONENT]),
        chapter(2, robot_villain_for_each_opponent, "II \u{2014} For each opponent, you create a 2/2 colorless Robot Villain artifact creature token."),
        chapter(
            3,
            artifact_creatures_gain_deathtouch_and_grow,
            "III \u{2014} Artifact creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on each of them.",
        ),
    ],
    ..oracle::AGE_OF_ULTRON
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_VILLAIN];
