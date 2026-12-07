use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_mechanics::{effects, rad, targets};
use cantrip_oracle as oracle;

/// "Whenever one or more nonland cards are milled" (CR 701.17a, 701.17c, 603.2c): each nonland card that a mill (the move
/// `ZoneReason::Mill`, always out of a library) put into a graveyard, or into exile in place of one (a replacement effect, CR
/// 701.17c: Rest in Peace), whoever's it was and whoever milled it. A card a replacement effect shuffles back into its library
/// (Darksteel Colossus) is recorded as a move from the library to the library with the same reason, so it is told apart by
/// where it went: only a move into a graveyard or exile counts, as only there can the card be found (CR 701.17c), the same
/// test the core's own mill uses. Whether it is a nonland card is judged on the card in the zone it moved to. The cards of one batch (one simultaneous mill) are one triggering, and each adds one to its
/// amount (`sums_per_subject`, whose subject here is the same for all): X, the number of nonland cards milled this way
/// (CR 603.3d).
fn nonland_card_milled(q: &dyn Query, _me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, reason, .. } = event else { return None };
    if *reason != ZoneReason::Mill || !(to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile)) || q.chars(*new).is(CardType::Land) {
        return None;
    }
    Some(Fired { subject: Target::None, data: [1, 0] })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            |g, _item| {
                rad::each_player_gets(g, 1);
                Ok(())
            },
            "Whenever this creature enters or attacks, each player gets a rad counter.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nonland_card_milled),
            effects::plus_one_counter_on_each_target,
            "Whenever one or more nonland cards are milled, put a +1/+1 counter on each of up to X target creatures, where X is the number of nonland cards milled this way.",
        )
        .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
        .sums_per_subject()
        .counted_by_amount(),
    ],
    ..oracle::THE_WISE_MOTHMAN
};
