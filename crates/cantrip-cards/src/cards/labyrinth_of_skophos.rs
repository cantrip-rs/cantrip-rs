use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Remove target attacking or blocking creature from combat." (CR 506.4): nothing if the creature is no longer a legal target.
fn remove_from_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.remove_from_combat(creature);
    Ok(())
}

/// "{T}: Add {C}." "{4}, {T}: Remove target attacking or blocking creature from combat."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP), remove_from_combat, "{4}, {T}: Remove target attacking or blocking creature from combat.")
            .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE]),
    ],
    ..oracle::LABYRINTH_OF_SKOPHOS
};
