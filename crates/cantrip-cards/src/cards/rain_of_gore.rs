use cantrip_api::*;
use cantrip_mechanics::replacements::loses_that_much_life;
use cantrip_oracle as oracle;

/// "If a spell or ability would cause its controller to gain life" (CR 614.1a, 109.5): a gain of any player's that a spell or ability
/// that player controls causes (`LifeChange::by`), lifelink's from the damage it deals among them (CR 120.2b, 120.3f). Life a spell or
/// ability makes another player gain, life gained as a cost is paid, and lifelink's from combat damage (the ruling of 2013-04-15) are
/// gained as usual.
fn would_make_its_controller_gain_life(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.amount > 0 && l.by == Some(l.player))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::LifeChange,
        would_make_its_controller_gain_life,
        loses_that_much_life,
        "you lose that much life instead",
    )],
    ..oracle::RAIN_OF_GORE
};
