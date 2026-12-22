use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "If an opponent had a green creature enter the battlefield under their control this turn" (CR 118.9): the creature's color
/// as it entered; the caster's own green creatures do not count.
fn an_opponent_had_a_green_creature_enter_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    let green = q.words(asker.source).color(Color::Green);
    q.history().entered().any(|e| {
        e.is(CardType::Creature)
            && e.chars(q).colors.has(green)
            && q.state().opponents_ever(asker.controller).any(|opponent| opponent == e.controller)
    })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_and_keep_tapped),
    ways: &[way(cost("{U}"), ZoneKind::Hand, "Pay {U}").condition(an_opponent_had_a_green_creature_enter_this_turn)],
    ..oracle::PERMAFROST_TRAP
};
