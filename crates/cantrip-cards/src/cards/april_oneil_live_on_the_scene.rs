use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever a Mutant, Ninja, or Turtle you control enters" (CR 603.6a): any permanent of one of the types, one trigger however many of
/// them it has, the types read through the words of April's text (CR 612.2).
fn mutant_ninja_or_turtle_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let words = q.words(me.source);
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller => {
            let chars = q.chars(*new);
            let named = [Subtype::Mutant, Subtype::Ninja, Subtype::Turtle].iter().any(|&s| chars.has_subtype(words.subtype(s)));
            if named { Fired::about(Target::Object(*new)) } else { None }
        }
        _ => None,
    }
}

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// Partner—Character select (CR 702.124i) is a rule of building a Commander deck and does nothing in play, so it needs no ability here.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, mutant_ninja_or_turtle_you_control_enters),
        investigate,
        "Whenever a Mutant, Ninja, or Turtle you control enters, investigate.",
    )],
    ..oracle::APRIL_ONEIL_LIVE_ON_THE_SCENE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
