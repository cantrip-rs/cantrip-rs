use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, tokens, triggers};
use cantrip_oracle as oracle;

/// "When a creature is put into an opponent's graveyard from the battlefield" (CR 603.10a, 400.3): a permanent goes to its owner's
/// graveyard, so the opponent is its owner, whoever controlled it. A creature token counts.
fn creature_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { to, .. } if q.state().opponents(me.controller).any(|o| *to == Zone::graveyard(o)) => {
            triggers::dying(q, me.source, triggers::Which::A, event, |q, old| q.chars(old).is(CardType::Creature))?;
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Both abilities read "if this card is in your graveyard", so they function only there (CR 113.6b), and ask it as they trigger
/// and as they resolve (CR 603.4).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_CREATURE_PUT_INTO_YOUR_GRAVEYARD_FROM_THE_BATTLEFIELD,
            tokens::create_zombies::<1>,
            "Whenever a nontoken creature is put into your graveyard from the battlefield, if this card is in your graveyard, create a 2/2 black Zombie creature token.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        .functions_in(IN_A_GRAVEYARD),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_put_into_an_opponents_graveyard),
            effects::exile_this,
            "When a creature is put into an opponent's graveyard from the battlefield, if this card is in your graveyard, exile this card.",
        )
        .condition(graveyards::this_card_is_in_your_graveyard)
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::BRIDGE_FROM_BELOW
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
