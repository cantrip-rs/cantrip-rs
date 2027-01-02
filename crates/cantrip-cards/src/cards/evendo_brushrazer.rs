use cantrip_api::*;
use cantrip_mechanics::{history, library::exile_your_top_card_with_this, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a nontoken permanent" (CR 701.21a, 603.10a, 111.7): judged as it was as it left, one sacrificed as
/// a cost counting. One trigger for each permanent.
fn you_sacrifice_a_nontoken_permanent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::sacrificed_by(q, me.controller, event)?;
    (!q.obj(old).token).then_some(()).and(Fired::PLAIN)
}

/// "During your turn, as long as you've sacrificed a nontoken permanent this turn, you may play cards exiled with this
/// creature": judged as a card would be played (CR 611.3a). The cards are those linked to this object (CR 607.2a); a land
/// is played under its usual timing and land drop (the ruling).
fn allows(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    let state = q.state();
    player == asker.controller
        && state.turn.active == player
        && history::sacrificed_this_turn(state, q.history(), player, |last| !state.obj(last.id).token)
        && q.exiled_with(q.linked_to(asker)).contains(&card)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_sacrifice_a_nontoken_permanent),
            exile_your_top_card_with_this,
            "Whenever you sacrifice a nontoken permanent, exile the top card of your library.",
        ),
        mana_ability(TAP.and(sacrifice(1, targets::filters::land)), add_n(Mana::R, 2), "{T}, Sacrifice a land: Add {R}{R}."),
    ],
    exile_casts: &[ExileCast {
        text: "During your turn, as long as you've sacrificed a nontoken permanent this turn, you may play cards exiled with this creature.",
        from: ZoneKind::Exile,
        allows,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::EVENDO_BRUSHRAZER
};
