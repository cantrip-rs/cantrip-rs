use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever two or more creatures your opponents control attack" (CR 508.1m, 603.2): the declaration of attackers by an opponent with
/// two or more creatures declared. Only the active player declares attackers, so one declaration is the whole attack, and the trigger
/// is once per declaration (a creature put onto the battlefield attacking was never declared, CR 508.4, and does not count).
fn opponents_declare_two_or_more_attackers(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { player, count } if *count >= 2 && q.state().opponents(me.controller).any(|o| o == *player) => Fired::PLAIN,
        _ => None,
    }
}

/// "This creature can't block this combat" (CR 509.1b, 611.2): on the source creature itself, until the end of the combat it is in.
fn this_cant_block_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CantBlock, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, opponents_declare_two_or_more_attackers),
        this_cant_block_this_combat,
        "Whenever two or more creatures your opponents control attack, this creature can't block this combat.",
    )],
    ..oracle::FLUMMOXED_CYCLOPS
};
