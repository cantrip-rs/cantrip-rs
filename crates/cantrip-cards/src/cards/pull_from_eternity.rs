use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Target face-up exiled card" (CR 115.1, 406.3): a card in exile, whoever owns it and whoever exiled it, that is face up (a
/// face-down exiled card is not one), and that has not become something else in exile. The copy a prepared permanent's
/// controller has there (CR 723.3c) is no card (CR 108.2).
fn face_up_exiled_card(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if {
        let obj = q.obj(id);
        obj.zone.is(ZoneKind::Exile) && obj.is_card() && obj.became.is_none() && !obj.face_down
    })
}

/// "Put target face-up exiled card into its owner's graveyard" (CR 400.3): the card goes to the graveyard of the player who
/// owns it, not the controller of this spell. A target that is no longer a legal one puts nothing (CR 608.2b).
fn put_it_into_its_owners_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = item.target(0).object() else { return Ok(()) };
    g.put_into_graveyard(&[card]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[TargetSpec { label: "Target face-up exiled card", ..target(face_up_exiled_card) }], put_it_into_its_owners_graveyard),
    ..oracle::PULL_FROM_ETERNITY
};
