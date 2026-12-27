use cantrip_api::*;
use cantrip_mechanics::{backup, typecycling};
use cantrip_oracle as oracle;

/// Backup 2 (CR 702.165a): two +1/+1 counters on target creature; if that's another creature, it gains menace until end of turn.
fn backup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    backup::resolve(g, item, 2, &[Keyword::Menace], None)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        typecycling::ability(Subtype::Swamp, mana("{2}"), "Swampcycling {2}"),
        backup::trigger("When this creature enters, put two +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.", backup),
    ],
    ..oracle::GLOOMFANG_MAULER
};
