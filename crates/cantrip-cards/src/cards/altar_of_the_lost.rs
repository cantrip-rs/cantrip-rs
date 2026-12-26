use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Add two mana in any combination of colors" (CR 106.1b): the restriction is the ability's (`only_for`, CR 106.6), and either mana pays
/// only for a spell that has flashback and is cast from a graveyard, whichever way it is cast from there.
fn add_two(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), 2)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add_by(add_two).yields_any(2).only_for(ManaRestriction::FlashbackSpellsFromGraveyards), "{T}: Add two mana in any combination of colors. Spend this mana only to cast spells with flashback from a graveyard.")],
    ..oracle::ALTAR_OF_THE_LOST
};
