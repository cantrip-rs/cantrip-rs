use cantrip_api::*;
use cantrip_mechanics::{effects, exert};
use cantrip_oracle as oracle;

/// "It can't be blocked this turn and you scry 1." (CR 509.1b, 701.22a): you scry even if this creature has left the battlefield.
fn unblockable_and_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_cant_be_blocked_this_turn(g, item)?;
    effects::scry(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[exert::as_it_attacks(
        unblockable_and_scry,
        "You may exert this creature as it attacks. When you do, it can't be blocked this turn and you scry 1.",
    )],
    ..oracle::CLOCKWORK_DROID
};
