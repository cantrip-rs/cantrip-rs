use cantrip_api::*;
use cantrip_mechanics::{effects, hand, history, library, triggers};
use cantrip_oracle as oracle;

/// "Draw a card, then exile a card from your hand face down. You may look at that card for as long as it remains exiled. You may
/// pay {4}{U}{U}. If you do, transform Jacob Hauken." (CR 118.12, 608.2c): all as one resolution.
fn draw_exile_then_may_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::draw_then_exile_a_card_face_down_with_this(g, item)?;
    effects::may_pay_to_transform(g, item, mana("{4}{U}{U}"))
}

/// "Exile the top card of your library face down. You may look at that card for as long as it remains exiled." (CR 406.3, 607.2a).
fn exile_the_top_card_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_face_down_with_this(g, item, item.controller, 1);
    Ok(())
}

/// "Once during each of your turns, you may play a land or cast a spell from among the cards exiled with this permanent"
/// (CR 601.3, 305.1, 607.2a): a card either face exiled, as it is one permanent; used up by a play made by it this turn.
fn once_during_each_of_your_turns(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller
        && q.state().turn.active == player
        && q.exiled_with(q.linked_to(asker)).contains(&card)
        && !history::permission_used_this_turn(q, asker)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exile_the_top_card_face_down,
        "At the beginning of your upkeep, exile the top card of your library face down. You may look at that card for as long as it remains exiled.",
    )],
    exile_casts: &[ExileCast {
        text: "Play without paying its mana cost",
        from: ZoneKind::Exile,
        allows: once_during_each_of_your_turns,
        additional: Cost::NONE,
        any_type: false,
        any_color: false, snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: Some(ManaCost::ZERO),
        spell_replacement: None,
    }],
    ..oracle::HAUKENS_INSIGHT
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        draw_exile_then_may_transform,
        "{T}: Draw a card, then exile a card from your hand face down. You may look at that card for as long as it remains exiled. You may pay {4}{U}{U}. If you do, transform Jacob Hauken.",
    )],
    back: Some(&BACK),
    ..oracle::JACOB_HAUKEN_INSPECTOR
};
