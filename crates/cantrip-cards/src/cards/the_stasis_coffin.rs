use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You gain protection from everything until your next turn." (CR 702.16j, 611.2a): you can't be targeted or enchanted and
/// all damage that would be dealt to you is prevented. The Coffin was exiled as a cost, so this is about the player alone.
fn protect_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::PlayerProtectionFromEverything, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}").and(EXILE_THIS),
        protect_you,
        "{2}, {T}, Exile The Stasis Coffin: You gain protection from everything until your next turn.",
    )],
    ..oracle::THE_STASIS_COFFIN
};
