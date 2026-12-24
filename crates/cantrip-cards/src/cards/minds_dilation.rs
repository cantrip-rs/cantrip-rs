use cantrip_api::*;
use cantrip_mechanics::{effects, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent casts their first spell each turn": the first spell that player cast this turn, whoever's turn it is
/// and whether or not this enchantment was there for it. The trigger is about that player.
fn an_opponent_casts_their_first_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { nth: 1, .. } => triggers::an_opponent_casts_a_spell(q, me, event),
        _ => None,
    }
}

/// "That player exiles the top card of their library. If it's a nonland card, you may cast it without paying its mana cost."
/// It is cast as this ability resolves (CR 608.2g); one that isn't cast stays in exile. Nothing is asked about a land
/// card, one with an Adventure too (it is a land card in exile, CR 716.4), nor about a card that went somewhere other than exile.
fn exile_their_top_card_and_may_cast_it_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(caster) = item.subject else { return Ok(()) };
    let Some(&top) = top_of_library(g, caster, 1).first() else { return Ok(()) };
    let exiled = g.exile(top);
    if g.obj(exiled).zone.is(ZoneKind::Exile) && !g.chars(exiled).is(CardType::Land) {
        effects::may_cast_without_paying(g, item.controller, exiled)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, an_opponent_casts_their_first_spell),
        exile_their_top_card_and_may_cast_it_free,
        "Whenever an opponent casts their first spell each turn, that player exiles the top card of their library. If it's a nonland card, you may cast it without paying its mana cost.",
    )],
    ..oracle::MINDS_DILATION
};
