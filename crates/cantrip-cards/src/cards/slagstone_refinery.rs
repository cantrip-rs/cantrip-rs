use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever this artifact or another nontoken artifact you control is put into a graveyard from the battlefield or is put
/// into exile from the battlefield" (CR 603.2, 603.10a): looked back on, so another artifact is judged as it last was on the
/// battlefield - its types, its controller, whether it was a token. This artifact counts whatever it was.
fn this_or_another_nontoken_artifact_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, from, to, .. } = event else { return None };
    let leaves = from.is(ZoneKind::Battlefield) && (to.is(ZoneKind::Graveyard) || to.is(ZoneKind::Exile));
    let mine = *old == me.source || (q.chars(*old).is(CardType::Artifact) && !q.obj(*old).token && q.controller(*old) == me.controller);
    (leaves && mine).then_some(Fired { subject: Target::None, data: [0, 0] })
}

/// "Create a tapped Powerstone token." (CR 111.10h).
fn create_a_tapped_powerstone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_nontoken_artifact_leaves),
        create_a_tapped_powerstone,
        "Whenever this artifact or another nontoken artifact you control is put into a graveyard from the battlefield or is put into exile from the battlefield, create a tapped Powerstone token.",
    )],
    ..oracle::SLAGSTONE_REFINERY
};
