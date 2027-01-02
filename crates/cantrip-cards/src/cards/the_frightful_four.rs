use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Whenever an opponent casts their first noncreature spell each turn" (CR 603.2, 601.2i): spells cast before this was on the
/// battlefield count. The trigger is about the spell, and carries who cast it ("that player"), fixed as it was cast.
fn opponents_first_noncreature_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if q.chars(*spell).is(CardType::Creature)
        || !history::first_noncreature_spell_this_turn(q, *spell, *player)
        || !q.state().opponents(me.controller).any(|o| o == *player)
    {
        return None;
    }
    Some(Fired { subject: Target::Object(*spell), data: [u32::from(player.0), 0] })
}

/// "That player loses life equal to that spell's mana value." (CR 119.3, 202.3, 608.2h): the spell's mana value as this
/// resolves, its X included, or as it last was on the stack.
fn lose_life_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let mana_value = g.mana_value(spell) as i32;
    g.lose_life(PlayerId(item.data[0] as u8), mana_value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, opponents_first_noncreature_spell),
        lose_life_equal_to_its_mana_value,
        "Whenever an opponent casts their first noncreature spell each turn, that player loses life equal to that spell's mana value.",
    )],
    ..oracle::THE_FRIGHTFUL_FOUR
};
