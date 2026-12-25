use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Exile all creatures blocked by this creature" (CR 509.1g, 607.2a): those it is blocking as the ability resolves, together,
/// remembered as exiled with it for its leaves ability. "It only exiles creatures if this card is still on the battlefield" (the
/// 2004 ruling), so nothing is exiled that its leaves ability, already resolved, could no longer return.
fn exile_creatures_blocked_by_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        g.exile_with(&g.creatures_blocked_by(item.object), g.linked(item), false);
    }
    Ok(())
}

/// Defender is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::END_OF_COMBAT, exile_creatures_blocked_by_this, "At end of combat, exile all creatures blocked by this creature."),
        triggered(
            triggers::THIS_LEAVES,
            effects::return_exiled_to_battlefield,
            "When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control.",
        ),
    ],
    ..oracle::WALL_OF_NETS
};
