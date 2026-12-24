use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever a creature with flying attacks" (CR 508.1, 603.2): the attacking creature, about which the trigger is, whoever
/// controls it, if it has flying as the game now has it.
fn creature_with_flying_attacks(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.chars(*attacker).keywords.has(Keyword::Flying) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

/// "It loses flying until end of turn" (CR 611.2a, 613.1f): the creature the trigger is about loses flying until the end of this turn.
fn attacker_loses_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_with_flying_attacks),
        attacker_loses_flying,
        "Whenever a creature with flying attacks, it loses flying until end of turn.",
    )],
    ..oracle::GRAVITY_WELL
};
