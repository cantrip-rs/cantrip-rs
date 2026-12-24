use cantrip_api::*;
use cantrip_mechanics::goad;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever you play a card with two or more card types" (CR 603.2, 305.1, 601.2a): a spell you cast or a land you play,
/// as it is when the event happens, with at least two card types. A copy that is cast is no card (CR 108.2, 707.12).
fn you_play_a_card_with_two_types(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && q.obj(*spell).is_card() && q.chars(*spell).types.iter().count() >= 2 => Fired::PLAIN,
        Event::LandPlayed { land, player, .. } if *player == me.controller && q.chars(*land).types.iter().count() >= 2 => Fired::PLAIN,
        _ => None,
    }
}

/// "Each player creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest of the game." (CR
/// 111.2, 701.15b): the tokens enter together, one for each player, and Rendmaw's controller is the goader of them all, their own too.
fn each_player_creates_goaded_birds(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let bird = g.card_id(&tokens::BLACK_BIRD);
    let birds: Vec<(CardId, PlayerId)> = g.state().apnap().map(|player| (bird, player)).collect();
    let created = g.create_tokens_worded(&birds, true, None, g.words(item.object))?;
    instruction(g, |g| {
        for bird in created {
            goad::goad_for(g, item, bird, Duration::Indefinite);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, each_player_creates_goaded_birds, "When Rendmaw enters, each player creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest of the game."),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_a_card_with_two_types),
            each_player_creates_goaded_birds,
            "Whenever you play a card with two or more card types, each player creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest of the game.",
        ),
    ],
    ..oracle::RENDMAW_CREAKING_NEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_BIRD];
