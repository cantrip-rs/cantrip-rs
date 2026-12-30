use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

/// "Activate only if this creature blocked or was blocked by a blue creature this turn" (CR 602.5b, 509.1g): asked of this turn's
/// blocks, either way round, and of the other creature's colors as the block was made. What has become of it since is no matter, nor
/// whether it is still there (CR 608.2i). Blue is read through the words of this card's text (CR 612.2).
fn blocked_or_was_blocked_by_a_blue_creature_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let this = asker.source;
    let blue = q.words(this).color(Color::Blue);
    q.history().select(EventQuery::kind(EventMask::BLOCKS).object(this).this_turn()).any(|record| match record.event {
        Event::Blocks { blocker, attacker_colors, .. } if blocker == this => attacker_colors.has(blue),
        Event::Blocks { attacker, blocker_colors, .. } if attacker == this => blocker_colors.has(blue),
        _ => false,
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}"),
        regenerate::this_effect,
        "{U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue creature this turn.",
    )
    .condition(blocked_or_was_blocked_by_a_blue_creature_this_turn)],
    ..oracle::SEA_TROLL
};
