use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "As long as you're the monarch, damage doesn't cause you to lose life" (CR 120.3a, 726.1): the life loss damage would cause its
/// controller, and no other loss of life. The damage is still dealt, so what triggers on it does, the monarch's own losing of the
/// title to combat damage (CR 726.2) among it.
fn life_you_would_lose_to_damage_as_the_monarch(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.damage && l.amount < 0 && l.player == asker.controller) && q.state().player(asker.controller).monarch
}

fn no_life_is_lost(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = 0;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        life_you_would_lose_to_damage_as_the_monarch,
        no_life_is_lost,
        "As long as you're the monarch, damage doesn't cause you to lose life.",
    )],
    ..oracle::ARCHON_OF_CORONATION
};
