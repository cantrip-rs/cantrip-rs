use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "The controller of target instant or sorcery spell copies it. That player may choose new targets for the copy." (CR 707.10,
/// 707.10c) The copier is the spell's controller, not Meletis's. Nothing if the spell is no longer on the stack (CR 608.2b).
fn spells_controller_copies_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let copier = g.controller(spell);
    g.copy_spell(spell, copier, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}").and(TAP), spells_controller_copies_it, "{2}{U}, {T}: The controller of target instant or sorcery spell copies it. That player may choose new targets for the copy.")
            .targets(&[targets::INSTANT_OR_SORCERY_SPELL]),
    ],
    ..oracle::MELETIS_CHARLATAN
};
