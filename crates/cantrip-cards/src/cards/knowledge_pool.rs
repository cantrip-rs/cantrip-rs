use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, choose, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Each player exiles the top three cards of their library" (CR 101.4, 607.2a): all together, linked to this artifact.
fn each_player_exiles_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let tops: Vec<ObjectId> = players.into_iter().flat_map(|p| top_of_library(g, p, 3)).collect();
    g.exile_with(&tops, g.linked(item), false);
    Ok(())
}

/// "Whenever a player casts a spell from their hand" (CR 603.2, 601.2a): about the spell, with the player who cast it.
fn a_player_casts_from_their_hand(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if cast_from_your_hand(q, *spell, *player) => {
            Some(Fired { subject: Target::Object(*spell), data: [u32::from(player.0), 0] })
        }
        _ => None,
    }
}

/// "That player exiles it. If the player does, they may cast a spell from among other cards exiled with this artifact without
/// paying its mana cost" (CR 608.2c, 608.2g, 118.9): the spell leaves the stack uncountered, one that can't be countered too, and
/// joins the pool. A spell that is gone already is not exiled, and nothing more happens. The free cast is of a card that was
/// there before, whoever owns it; it is not from a hand, so it triggers nothing here.
fn exile_it_and_cast_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let player = PlayerId(item.data[0] as u8);
    let linked = g.linked(item);
    let others = g.exiled_with(linked);
    if g.obj(spell).became.is_some() {
        return Ok(());
    }
    g.remove_spell(spell, CounterTo::Exile);
    let Some(exiled) = g.obj(spell).became.filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)) else { return Ok(()) };
    g.link_exiled(&[exiled], linked);
    choose::cast_up_to_free(g, player, item.object, &others, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, each_player_exiles_three, "Imprint \u{2014} When this artifact enters, each player exiles the top three cards of their library."),
        triggered(
            when(EventMask::SPELL_CAST, a_player_casts_from_their_hand),
            exile_it_and_cast_another,
            "Whenever a player casts a spell from their hand, that player exiles it. If the player does, they may cast a spell from among other cards exiled with this artifact without paying its mana cost.",
        ),
    ],
    ..oracle::KNOWLEDGE_POOL
};
