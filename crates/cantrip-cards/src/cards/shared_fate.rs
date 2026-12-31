use cantrip_api::*;
use cantrip_mechanics::replacements::instead_of_drawing;
use cantrip_mechanics::{choose, top_of_library};
use cantrip_oracle as oracle;

/// "If a player would draw a card" (CR 614.1a): any player, whoever controls this enchantment.
fn a_player_would_draw(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(_))
}

/// "That player exiles the top card of one of their opponents' libraries face down instead" (CR 614.6, 406.3): the player who would
/// have drawn chooses among their opponents with a card in their library, since an impossible option can't be chosen (CR 608.2d,
/// 101.3); where every library is empty nothing is exiled and the draw is still replaced (CR 614.6, and the ruling of
/// 2004-12-01). The player may look at the card they exiled; it is the only look this
/// enchantment gives at it, so the card itself tells who exiled it (`they_exiled_it`).
fn exile_the_top_card_of_an_opponents_library(g: &mut dyn Game, asker: &Asker, replaced: &[Replaced]) -> Vec<Together> {
    let [Replaced { before: Proposal::Draw(draw), .. }] = replaced else { return Vec::new() };
    let player = draw.player;
    let opponents: Vec<PlayerId> = g.state().opponents(player).filter(|&p| !top_of_library(g, p, 1).is_empty()).collect();
    let opponent = match opponents.len() {
        0 | 1 => opponents.first().copied(),
        _ => choose::player(g, player, asker.source, opponents, "has the top card of their library exiled", 0).ok().flatten(),
    };
    let Some(opponent) = opponent else { return Vec::new() };
    let top = top_of_library(g, opponent, 1);
    let exiled = g.exile_face_down(&top, Some(g.linked_to(asker)));
    g.look_at(player, &exiled);
    Vec::new()
}

/// "Cards they exiled with this enchantment" (CR 607.2a): `player` exiled `card` with this very enchantment. A card exiled face
/// down from a library is seen by nobody but the player shown it, the one who exiled it.
fn they_exiled_it(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    q.obj(card).seen_by & (1 << player.0) != 0 && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Draw,
        a_player_would_draw,
        instead_of_drawing,
        "If a player would draw a card, that player exiles the top card of one of their opponents' libraries face down instead.",
    )
    .then(exile_the_top_card_of_an_opponents_library)],
    exile_casts: &[ExileCast {
        text: "Each player may look at cards they exiled with this enchantment, and they may play lands and cast spells from among those cards.",
        from: ZoneKind::Exile,
        allows: they_exiled_it,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::SHARED_FATE
};
