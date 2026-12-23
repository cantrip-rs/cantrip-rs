use cantrip_api::*;
use cantrip_mechanics::{explore, replacements, tokens, triggers};
use cantrip_oracle as oracle;

/// "... instead it explores, then it explores again" (CR 614.1a, 614.6): this explore comes first, in full, and then the one that was
/// replaced goes on as it was. This effect has already applied, so it does not meet the added explore (CR 614.5); one that has not,
/// a second Topography Tracker or Twists and Turns, does.
fn explore_once_more(g: &mut dyn Game, _: &Asker, replaced: &[Replaced]) -> Vec<Together> {
    for part in replaced {
        if let Proposal::Explore(e) = part.before {
            let _ = explore(g, e.creature);
        }
    }
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| tokens::create_map(g, item.controller), "When this creature enters, create a Map token.")],
    replacements: &[replacement(
        ReplacementKind::Explore,
        replacements::your_creature_would_explore,
        replacements::the_explore_goes_on,
        "it explores, then it explores again",
    )
    .then(explore_once_more)],
    ..oracle::TOPOGRAPHY_TRACKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::MAP];
