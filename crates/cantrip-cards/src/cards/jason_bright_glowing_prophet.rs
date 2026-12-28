use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Zombie or Mutant you control dies, if its power was different from its base power" (CR 700.4, 603.4,
/// 603.10a, 608.2h, 613.4): all of it read of the permanent as it last was on the battlefield, which nothing changes
/// afterwards, the two types through the words of the text (CR 612). Jason Bright is one of them.
fn a_zombie_or_mutant_of_yours_with_changed_power_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        let words = q.words(me.source);
        let chars = q.chars(old);
        (chars.has_subtype(words.subtype(Subtype::Zombie)) || chars.has_subtype(words.subtype(Subtype::Mutant))) && chars.power != chars.base_power
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Put a +1/+1 counter on target creature you control. It gains flying until end of turn." (CR 122.1, 608.2b, 611.2a.)
fn counter_and_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    effects::first_target_gains_flying(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_zombie_or_mutant_of_yours_with_changed_power_dies),
            |g, item| effects::draw(g, item, 1),
            "Whenever a Zombie or Mutant you control dies, if its power was different from its base power, draw a card.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::filters::creature)),
            counter_and_flying,
            "Come Fly With Me \u{2014} {2}, Sacrifice a creature: Put a +1/+1 counter on target creature you control. It gains flying until end of turn.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::JASON_BRIGHT_GLOWING_PROPHET
};
