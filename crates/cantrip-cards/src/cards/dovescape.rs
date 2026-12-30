use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player casts a noncreature spell" (CR 603.2, 601.2i): any player, this one's controller too, a spell cast and not
/// copied (CR 707.10), noncreature as it stands on the stack. About the spell and its caster.
fn a_player_casts_a_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } if q.chars(spell).is(CardType::Creature) => None,
        _ => triggers::a_player_casts_a_spell_about_it(q, me, event),
    }
}

/// "Counter that spell. That player creates X 1/1 white and blue Bird creature tokens with flying, where X is the spell's mana
/// value." (CR 701.6a, 608.2h, 202.3e): the two are separate, so the Birds are made though the spell can't be countered or has
/// left the stack (rulings 2006-05-01). Its mana value is as it is on the stack, or as it last was there.
fn counter_it_and_birds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let caster = PlayerId(item.data[0] as u8);
    let x = g.mana_value(spell);
    g.counter(spell);
    g.end_sentence();
    tokens::create(g, caster, &tokens::WHITE_AND_BLUE_BIRD, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, a_player_casts_a_noncreature_spell),
        counter_it_and_birds,
        "Whenever a player casts a noncreature spell, counter that spell. That player creates X 1/1 white and blue Bird creature tokens with flying, where X is the spell's mana value.",
    )],
    ..oracle::DOVESCAPE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_AND_BLUE_BIRD];
