use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Take an extra turn after this one. Exile Temporal Mastery." (CR 500.7): the extra turn is the controller's, and the exile is
/// the spell's last instruction, so it is exiled as it resolves rather than put into the graveyard (CR 608.2n). Miracle {1}{U}
/// (CR 702.94a) is the core's: the reveal as it is drawn and the linked triggered ability.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, 1);
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    miracle: Some(mana("{1}{U}")),
    ..oracle::TEMPORAL_MASTERY
};
