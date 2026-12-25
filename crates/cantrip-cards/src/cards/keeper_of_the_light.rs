use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target opponent who has more life than you do as you activate this ability" (CR 115.1, 602.2b): only the life totals of the
/// activation count, whenever the target is judged - as it is first chosen, checked as the ability resolves (CR 608.2b), or
/// changed (CR 115.7a). Once activated, they are the totals now less every change since (`Query::event_data`).
fn opponent_with_more_life_as_you_activate(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Player(player) = t else { return false };
    let you = asker.controller;
    let [activated, _] = q.event_data();
    let since = q.events().get(activated as usize..).unwrap_or(&[]);
    let life = |of: PlayerId| {
        let changed: i32 = since.iter().map(|r| match r.event {
            Event::LifeChange { player, delta, .. } if player == of => delta,
            _ => 0,
        }).sum();
        q.state().player(of).life - changed
    };
    q.state().opponents(you).any(|p| p == player) && life(player) > life(you)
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
