use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS, THIS_TRANSFORMS};
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "A non-Angel creature you control dies" (CR 700.4, 603.10a): the creature as it last was on the battlefield, Angel read
/// through this card's words (CR 612.2).
fn a_non_angel_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let angel = lands::word(q, me.source, lands::sub(Subtype::Angel));
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && !chars.has_subtype(angel)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Transform Avacyn at the beginning of the next upkeep" (CR 603.7): the next upkeep of any player. It transforms her only if
/// she has not transformed since the delayed ability was created (CR 701.27g), so a second one does nothing.
fn transform_at_the_next_upkeep(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.delayed_trigger(DelayedWhen::Step { step: Step::Upkeep, on_turn_of: None }, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "It deals 3 damage to each other creature and each opponent" (CR 120.3): all at once.
fn three_damage_to_each_other_creature_and_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    let mut hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != source && g.chars(id).is(CardType::Creature))
        .map(|id| (source, Target::Object(id), 3))
        .collect();
    hits.extend(g.state().opponents(item.controller).map(|player| (source, Target::Player(player), 3)));
    g.damage_together(&hits);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TRANSFORMS,
        three_damage_to_each_other_creature_and_opponent,
        "When this creature transforms into Avacyn, the Purifier, it deals 3 damage to each other creature and each opponent.",
    )],
    ..oracle::AVACYN_THE_PURIFIER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
            "When Archangel Avacyn enters, creatures you control gain indestructible until end of turn.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_non_angel_creature_you_control_dies),
            transform_at_the_next_upkeep,
            "When a non-Angel creature you control dies, transform Archangel Avacyn at the beginning of the next upkeep.",
        ),
    ],
    delayed: &[delayed_trigger(effects::transform_self, "Transform Archangel Avacyn.")],
    back: Some(&BACK),
    ..oracle::ARCHANGEL_AVACYN
};
