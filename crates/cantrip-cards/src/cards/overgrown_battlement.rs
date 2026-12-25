use cantrip_api::*;
use cantrip_mechanics::creatures_with_defender_you_control;
use cantrip_oracle as oracle;

/// "{T}: Add {G} for each creature you control with defender." (CR 106.4, 605.3b): a mana ability, so the creatures are
/// counted as it resolves, at once - each creature its controller controls that has defender through the layers (this one
/// among them while it has it); an opponent's do not count, and none adds nothing. Defender itself is a core keyword
/// (content JSON, CR 702.3).
fn add_green_for_each_defender(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let defenders = creatures_with_defender_you_control(g, asker.controller);
    if defenders > 0 {
        g.add_mana(asker.controller, Mana::G, defenders as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_by(add_green_for_each_defender), "{T}: Add {G} for each creature you control with defender.")],
    ..oracle::OVERGROWN_BATTLEMENT
};
