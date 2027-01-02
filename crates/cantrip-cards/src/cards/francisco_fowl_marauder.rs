use cantrip_api::history::DamageDealt;
use cantrip_api::*;
use cantrip_mechanics::explore;
use cantrip_oracle as oracle;

/// "Whenever one or more Pirates you control deal damage to a player" (CR 603.2c, 109.2): damage, combat or not, from a permanent of
/// yours that was a Pirate as it dealt it, to any player, you among them; about that player, so `sums_per_subject` makes one trigger for
/// each player damaged at once. The word Pirate is read through this card's text (CR 612.2).
fn pirates_you_control_deal_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let dealt = DamageDealt::of(event)?;
    let pirate = q.words(me.source).subtype(Subtype::Pirate);
    match dealt.target {
        Target::Player(player)
            if dealt.amount > 0
                && dealt.controller == me.controller
                && q.obj(dealt.source).zone.is(ZoneKind::Battlefield)
                && dealt.chars(q).has_subtype(pirate) =>
        {
            Fired::about(Target::Player(player))
        }
        _ => None,
    }
}

/// Partner is a deck-building rule (CR 702.124a) with nothing to do in the game.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, pirates_you_control_deal_damage_to_a_player),
        // It explores even if it has left the battlefield (CR 701.44c).
        |g, item| explore(g, item.object),
        "Whenever one or more Pirates you control deal damage to a player, Francisco explores.",
    )
    .sums_per_subject()],
    ..oracle::FRANCISCO_FOWL_MARAUDER
};
