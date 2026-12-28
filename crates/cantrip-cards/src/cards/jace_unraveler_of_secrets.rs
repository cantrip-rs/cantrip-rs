use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

// --- The emblem ---------------------------------------------------------------------------------------------------

const EMBLEM_TEXT: &str = "Whenever an opponent casts their first spell each turn, counter that spell.";

/// The first spell each opponent casts in a turn (`Event::SpellCast::nth` counts each player's own casts, CR 603.2, 601.2i): the
/// emblem's controller is not their own opponent, so their casts do not fire it.
fn opponents_first_spell_each_turn(_q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, nth: 1, .. } if *player != me.controller => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "Counter that spell": the spell the trigger is about is countered (CR 701.6a).
fn counter_that_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = item.subject.object() {
        g.counter(spell);
    }
    Ok(())
}

/// "\u{2212}8: You get an emblem with ..." (CR 114.2): the emblem's controller is the planeswalker's controller.
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Jace, Unraveler of Secrets emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, opponents_first_spell_each_turn),
        counter_that_spell,
        EMBLEM_TEXT,
    )],
    text: EMBLEM_TEXT,
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::scry_then_draw::<1>, "+1: Scry 1, then draw a card."),
        ability(loyalty(-2), effects::return_first_target_to_hand, "\u{2212}2: Return target creature to its owner's hand.").targets(&[targets::CREATURE]),
        ability(loyalty(-8), emblem, "\u{2212}8: You get an emblem with \"Whenever an opponent casts their first spell each turn, counter that spell.\""),
    ],
    ..oracle::JACE_UNRAVELER_OF_SECRETS
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
