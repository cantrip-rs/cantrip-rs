use cantrip_api::*;
use cantrip_mechanics::{history, library, top_of_library, triggers};
use cantrip_oracle as oracle;

const ENTERS_AND_LOSES: &str = "When this enchantment enters and whenever an opponent loses the game, exile the top card of each player's library.";
const PLAY: &str = "During each player's turn, that player may play a land or cast a spell from among cards exiled with this enchantment, and they may spend mana as though it were mana of any color to cast that spell.";

/// "Exile the top card of each player's library." (CR 406.3, 607.2a): all at once, face up, exiled with this enchantment.
fn exile_each_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tops = library::top_card_of_each_library(g);
    g.exile_with(&tops, g.linked(item), false);
    Ok(())
}

/// "Whenever an opponent loses the game" (CR 104.3, 603.2), however they lose, unless its owner is among those who lose: then this
/// enchantment "leaves the game with them and the first ability won't trigger" (the ruling, 2021-07-23), though a loss looks back
/// (CR 603.10f).
fn an_opponent_loses_the_game(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::GameLost { player, .. } = *event else { return None };
    let stays = q.state().in_game(q.obj(me.source).owner);
    (stays && q.state().opponents_ever(me.controller).any(|p| p == player)).then_some(()).and(Fired::PLAIN)
}

/// "That player may play a land or cast a spell from among cards exiled with this enchantment" during their turn (CR 601.3, 305.1,
/// 607.2a): one of the two, once each turn (the ruling, 2021-07-23), at the usual times.
fn may_play_during_own_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    q.state().turn.active == player && !history::permission_used_this_turn(q, asker) && q.exiled_with(q.linked_to(asker)).contains(&card)
}

/// "When they do" (CR 603.2): a land play or a cast this enchantment's permission allowed, about the player who did.
fn a_player_plays_one_this_way(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (player, by) = match *event {
        Event::LandPlayed { player, granted_by, .. } => (player, granted_by.some()),
        _ => {
            let Event::SpellCast { spell, player, .. } = *event else { return None };
            (player, q.history().cast_of(spell).and_then(|cast| cast.granted_by()))
        }
    };
    by.filter(|grant| grant.object == me.source).and(Some(Target::Player(player))).and_then(Fired::about)
}

/// "Exile the top card of their library", with this enchantment as the others are.
fn exile_their_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    g.exile_with(&top, g.linked(item), false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, exile_each_top_card, ENTERS_AND_LOSES),
        triggered(when_asked(EventMask::GAME_OVER, an_opponent_loses_the_game), exile_each_top_card, ENTERS_AND_LOSES),
        triggered(
            when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), a_player_plays_one_this_way),
            exile_their_top_card,
            "When they do, exile the top card of their library.",
        ),
    ],
    // "They may spend mana as though it were mana of any color to cast that spell" (CR 609.4b).
    exile_casts: &[ExileCast {
        text: PLAY,
        from: ZoneKind::Exile,
        allows: may_play_during_own_turn,
        additional: Cost::NONE,
        any_type: false,
        any_color: true,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::SHARE_THE_SPOILS
};
