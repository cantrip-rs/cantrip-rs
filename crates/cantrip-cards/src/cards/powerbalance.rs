use cantrip_api::*;
use cantrip_mechanics::{choose, effects::ask_may, top_of_library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealForPowerbalance",
    "reveal the top card of your library?",
    "If you do, you may cast that card without paying its mana cost if the two spells have the same mana value",
    "Reveal it",
    "Don't reveal",
);

/// "Whenever an opponent casts a spell", about that spell, whose mana value the effect reads.
fn an_opponent_casts_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::an_opponent_casts_a_spell(q, me, event)?;
    Fired::about(Target::Object(*spell))
}

/// "You may reveal the top card of your library. If you do, you may cast that card without paying its mana cost if the two
/// spells have the same mana value." It is the spell the card would be that is compared (the rulings: an Adventure's or a
/// split card's half by its own mana value, X as 0), with the opponent's spell as it is or last was on the stack. A card that
/// isn't cast stays on top.
fn reveal_and_cast_free_if_same_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let top = top_of_library(g, you, 1);
    if top.is_empty() || !ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? {
        return Ok(());
    }
    g.reveal(you, &top);
    let mana_value = g.mana_value(spell);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &top, 1, terms, |_, _, way| way.mana_value == mana_value)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_a_spell),
        reveal_and_cast_free_if_same_mana_value,
        "Whenever an opponent casts a spell, you may reveal the top card of your library. If you do, you may cast that card without paying its mana cost if the two spells have the same mana value.",
    )],
    ..oracle::POWERBALANCE
};
