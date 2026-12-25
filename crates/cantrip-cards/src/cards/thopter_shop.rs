use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];

/// "Whenever one or more artifact creatures you control die" (CR 700.4, 603.10a, 603.2c): a permanent that was both an artifact and a
/// creature as it last was on the battlefield, under the controller it last had. Each death is its own event, so `once_per_batch`
/// makes several at once one trigger.
fn artifact_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        q.chars(old).is(CardType::Artifact) && q.chars(old).is(CardType::Creature)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, artifact_creature_you_control_dies),
            effects::draw_a_card,
            "Whenever one or more artifact creatures you control die, draw a card. This ability triggers only once each turn.",
        )
        .once_per_batch()
        .triggers_each_turn(1),
        ability(
            cost("{2}{W}").and(TAP),
            tokens::create_a_thopter,
            "{2}{W}, {T}: Create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    ],
    ..oracle::THOPTER_SHOP
};
