use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 3/3 red Ogre creature token (CR 111.4).
pub static OGRE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Ogre)
};

const PAY: Question = Question::new("Ogre", "pay {cost} for {subject}'s attack?", "If you don't, a 3/3 Ogre token is created", "Pay {cost}", "Don't pay");

/// "Whenever a creature an opponent controls attacks, if you're the defending player" (CR 508.3a, 508.5): each creature
/// declared, a planeswalker's or battle's defender too (`Event::Attacks::defending`, the 2023-07-28 ruling). About the
/// attacker.
fn an_opponents_creature_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defending, .. } if *defending == me.controller && q.controller(*attacker) != me.controller => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "If you're the defending player, create a 3/3 red Ogre creature token unless that creature's controller pays {3}" (CR
/// 603.4, 118.12a): the "if" asked again of the same attacker as this resolves (CR 508.5, as it last was if it has left),
/// and its controller as it is then, or last was.
fn ogre_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let payer = g.controller(attacker);
    let owed = g.defending_player(attacker) == Some(item.controller)
        && !(g.state().in_game(payer) && g.may_pay(g.item_asker(item, payer), item.object, Cost::mana(mana("{3}")), &PAY)?);
    if owed {
        tokens::create(g, item.controller, &OGRE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, an_opponents_creature_attacks_you),
        ogre_unless_paid,
        "Whenever a creature an opponent controls attacks, if you're the defending player, create a 3/3 red Ogre creature token unless that creature's controller pays {3}.",
    )],
    ..oracle::KAZUUL_TYRANT_OF_THE_CLIFFS
};

pub static EXTRA: &[&CardDef] = &[&OGRE];
