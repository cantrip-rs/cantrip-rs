use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that's both blue and red": the spell's colors as it is on the stack (CR 601.2i), its controller's
/// spells only. A spell that is blue and red in addition to other colors counts; a spell with one of the two colors does not
/// (CR 105.2). Both color words are read through this permanent's own text, as the other color-word triggers do (CR 612.2).
fn blue_and_red_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller => {
            let colors = q.chars(*spell).colors;
            let words = q.words(me.source);
            if colors.has(words.color(Color::Blue)) && colors.has(words.color(Color::Red)) { Fired::PLAIN } else { None }
        }
        _ => None,
    }
}
const BLUE_AND_RED_SPELL_YOU_CAST: Trigger = when_asked(EventMask::SPELL_CAST, blue_and_red_spell_you_cast);

/// "This creature has base power and toughness 3/3 until end of turn and can't be blocked this turn." The base P/T is a set value
/// in layer 7b, so counters and pump effects from layer 7c still add to it (CR 613.4b-c); the restriction is CR 509.1b.
/// Both effects end in the cleanup step (CR 611.2a, 514.2).
fn becomes_3_3_and_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::SetPt(3, 3), Duration::EndOfTurn);
        g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BLUE_AND_RED_SPELL_YOU_CAST,
        becomes_3_3_and_cant_be_blocked,
        "Whenever you cast a spell that's both blue and red, this creature has base power and toughness 3/3 until end of turn and can't be blocked this turn.",
    )],
    ..oracle::RIVERFALL_MIMIC
};
