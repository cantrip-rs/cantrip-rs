use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of each opponent's library. You may play those cards for as long as they remain exiled. If you cast a
/// spell this way, you may spend mana as though it were mana of any color to cast it." (CR 406.3, 305.1, 601.3, 609.4b).
fn exile_tops_and_may_play_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = library::each_opponent_exiles_top(g, item.controller, 1);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, item.controller, PlayGrant { lands: true, any_color: true, expiry: Expiry::Never, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Whenever a nonland permanent an opponent owns enters the battlefield under your control" (CR 603.6a, 108.3): a token is
/// owned by the player who created it (CR 111.2). The permanent is the subject.
fn an_opponents_nonland_permanent_enters_under_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.state().opponents(me.controller).any(|p| p == q.obj(*new).owner)
                && !q.chars(*new).is(CardType::Land) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "They lose life equal to its mana value" (CR 202.3, 608.2h): its owner, and the mana value as it last existed if it has left.
fn its_owner_loses_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(permanent) = item.subject else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    let value = g.mana_value(permanent) as i32;
    g.lose_life(owner, value);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            exile_tops_and_may_play_them,
            "At the beginning of your end step, exile the top card of each opponent's library. You may play those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of any color to cast it.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, an_opponents_nonland_permanent_enters_under_you),
            its_owner_loses_life,
            "Whenever a nonland permanent an opponent owns enters the battlefield under your control, they lose life equal to its mana value.",
        ),
    ],
    ..oracle::BRAINSTEALER_DRAGON
};
