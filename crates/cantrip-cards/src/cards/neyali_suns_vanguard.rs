use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "Attacking tokens you control" (CR 111.1, 506.4, 613.1f): an attacking creature under the source's controller's control that is
/// a token, one put onto the battlefield attacking included.
fn attacking_tokens_you_control(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    view.state().obj(affected).token && statics::attacking_creatures_you_control(view, source, affected, so_far)
}

/// "Whenever one or more tokens you control attack a player" (CR 508.1m, 603.2c): each player attacked is a batch of its own
/// (`batch_by_data`), so it triggers once for each, and never for a planeswalker or battle attacked (the rulings).
fn a_token_you_control_attacks_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. } if q.obj(*attacker).token && q.controller(*attacker) == me.controller => {
            Some(Fired { subject: Target::Object(*attacker), data: [0, u32::from(player.0)] })
        }
        _ => None,
    }
}

/// "Exile the top card of your library. During any turn you attacked with a token, you may play that card" (CR 305.1, 508.1,
/// 601.3): playable for as long as it stays in exile, whatever becomes of Neyali (the ruling).
fn exile_top_play_when_a_token_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let when = Some(PlayCondition::AttackedWithATokenThisTurn);
    library::exile_top_may_play(g, you, 1, you, PlayGrant { lands: true, when, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        attacking_tokens_you_control,
        statics::have_double_strike,
        "Attacking tokens you control have double strike.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, a_token_you_control_attacks_a_player),
        exile_top_play_when_a_token_attacked,
        "Whenever one or more tokens you control attack a player, exile the top card of your library. During any turn you attacked with a token, you may play that card.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::NEYALI_SUNS_VANGUARD
};
