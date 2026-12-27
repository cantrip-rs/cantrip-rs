use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// Roll a d10, then put the target into its owner's library just beneath the top X cards, X the result (below zero it is zero, CR
/// 107.1b). A target that is no longer legal makes the ability do nothing, so no roll is made.
fn roll_then_put_beneath_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(id) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.roll_die(item.controller, 10).result.max(0) as usize;
    g.put_into_library(&[id], LibraryPlace::FromTop(x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{5}, {T}").and(EXILE_THIS),
            roll_then_put_beneath_top,
            "{5}, {T}, Exile this land: Roll a d10. Put target artifact, creature, or planeswalker into its owner's library just beneath the top X cards of that library, where X is the result. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::ARTIFACT_CREATURE_OR_PLANESWALKER]),
    ],
    ..oracle::UNDERDARK_RIFT
};
