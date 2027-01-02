use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever an instant or sorcery spell you control deals damage to an opponent" (CR 603.2, 120.3): damage of more than 0 dealt by an
/// instant or sorcery spell (CR 109.2b, 112.1), not a card that was cycled, whose controller is this creature's controller, to a player
/// who is an opponent of that controller. The player dealt the damage is the subject, so the effect can name "that player" (CR 603.7c).
fn instant_or_sorcery_damage_to_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, target: Target::Player(opponent), amount, controller, .. } = event else { return None };
    if *amount == 0 || *controller != me.controller || !q.state().opponents(me.controller).any(|o| o == *opponent) {
        return None;
    }
    let c = q.chars(*source);
    if targets::spell_or_last_known(q, *source).is_some() && (c.is(CardType::Instant) || c.is(CardType::Sorcery)) {
        Fired::about(Target::Player(*opponent))
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, instant_or_sorcery_damage_to_opponent),
        effects::this_deals_that_much_damage_to_target,
        "Whenever an instant or sorcery spell you control deals damage to an opponent, this creature deals that much damage to target creature that player controls.",
    )
    .damage_amount()
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::SATYR_FIREDANCER
};
