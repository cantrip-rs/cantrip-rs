use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects};
use cantrip_oracle as oracle;

/// "Whenever a Swamp, Mountain, black permanent, or red permanent becomes tapped" (CR 603.2): once for a permanent, however many of the
/// four it is, the land types and the colors read through this enchantment's text (CR 612.2).
fn a_swamp_mountain_black_or_red_permanent_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent, .. } = event else { return None };
    let (words, chars) = (q.words(me.source), q.chars(*permanent));
    let land = [Subtype::Swamp, Subtype::Mountain].into_iter().any(|subtype| chars.has_subtype(words.subtype(subtype)));
    let colored = [Color::Black, Color::Red].into_iter().any(|color| chars.colors.has(words.color(color)));
    if land || colored { Fired::about(Target::Object(*permanent)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{W}")),
            "Cumulative upkeep {W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(
            when_asked(EventMask::TAPPED, a_swamp_mountain_black_or_red_permanent_becomes_tapped),
            effects::ping_subject_controller::<1>,
            "Whenever a Swamp, Mountain, black permanent, or red permanent becomes tapped, this enchantment deals 1 damage to that permanent's controller.",
        ),
    ],
    ..oracle::ROYAL_DECREE
};
