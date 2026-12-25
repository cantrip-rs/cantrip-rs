use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever a creature attacks one of your opponents or a planeswalker an opponent controls" (CR 508.3a): any creature, whoever
/// controls it, declared attacking a player other than this ability's controller or a planeswalker such a player controls.
fn creature_attacks_an_opponent_or_their_planeswalker(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender, .. } = event else { return None };
    let attacks_an_opponent = match defender {
        Target::Player(p) => *p != me.controller,
        Target::Object(id) => q.controller(*id) != me.controller && q.chars(*id).is(CardType::Planeswalker),
        _ => false,
    };
    if attacks_an_opponent { Fired::about(Target::Object(*attacker)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_attacks_an_opponent_or_their_planeswalker),
        triggers::subject_gets::<2, 0>,
        "Whenever a creature attacks one of your opponents or a planeswalker an opponent controls, that creature gets +2/+0 until end of turn.",
    )],
    ..oracle::GAHIJI_HONORED_ONE
};
