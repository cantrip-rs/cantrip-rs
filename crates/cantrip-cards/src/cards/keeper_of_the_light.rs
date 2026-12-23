use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target opponent who has more life than you do as you activate this ability" (CR 115.1, 602.2b): the life totals count only while
/// the target is chosen for the activation. Checked again as the ability resolves (CR 608.2b), the target need only be an opponent.
/// `announced_x` is what tells the two apart: a resolving ability always has one (0 without {X}).
fn opponent_with_more_life_as_you_activate(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Player(player) = t else { return false };
    let you = asker.controller;
    let resolving = q.announced_x().is_some() && q.activation_under_way().is_none();
    q.state().opponents(you).any(|p| p == player) && (resolving || q.state().player(player).life > q.state().player(you).life)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        effects::gain_life_amount::<3>,
        "{W}, {T}: Choose target opponent who has more life than you do as you activate this ability. You gain 3 life.",
    )
    .targets(&[target(opponent_with_more_life_as_you_activate)])],
    ..oracle::KEEPER_OF_THE_LIGHT
};
