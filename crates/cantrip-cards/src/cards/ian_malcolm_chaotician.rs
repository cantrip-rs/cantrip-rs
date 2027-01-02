use cantrip_api::*;
use cantrip_mechanics::{history, top_of_library, triggers::A_PLAYER_DRAWS_THEIR_SECOND_CARD};
use cantrip_oracle as oracle;

/// "That player exiles the top card of their library" (CR 406.3): face up, exiled with Ian Malcolm (CR 607.2a), where the last
/// ability finds it. An empty library exiles nothing.
fn that_player_exiles_their_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    g.exile_with(&top, g.linked(item), false);
    Ok(())
}

/// "During each player's turn, that player may cast a spell from among the cards they don't own exiled with Ian Malcolm" (CR 601.3,
/// 607.2a): the active player, whoever controls Ian Malcolm, and one spell a turn, at the time its type allows and for its costs. A
/// land card is not cast. The spell counts once cast, countered or not; another Ian Malcolm is another permission (CR 113.2c).
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    q.state().turn.active == player
        && q.obj(card).owner != player
        && q.exiled_with(q.linked_to(asker)).contains(&card)
        && !history::permission_used_this_turn(q, asker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        A_PLAYER_DRAWS_THEIR_SECOND_CARD,
        that_player_exiles_their_top_card,
        "Whenever a player draws their second card each turn, that player exiles the top card of their library.",
    )],
    // "... and mana of any type can be spent to cast it" (CR 609.4b).
    exile_casts: &[ExileCast {
        text: "Cast one during your turn, with mana of any type",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: true,
        any_color: false,
        snow_as_any_color: false,
        lands: false,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::IAN_MALCOLM_CHAOTICIAN
};
