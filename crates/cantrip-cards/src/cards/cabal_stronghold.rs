use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "{3}, {T}: Add {B} for each basic Swamp you control" (CR 605.1a, 106.4, 205.4a): the basic supertype is what counts, so a
/// nonbasic Swamp such as Bayou is not one.
fn add_for_each_basic_swamp(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let swamp = lands::word(g, asker.source, lands::sub(Subtype::Swamp));
    let controlled = g.permanents_of(asker.controller);
    let count = controlled.into_iter().filter(|&id| g.chars(id).has_subtype(swamp) && lands::is_basic_land_card(g, id)).count();
    g.add_mana(asker.controller, Mana::B, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{3}, {T}"), add_by(add_for_each_basic_swamp), "{3}, {T}: Add {B} for each basic Swamp you control."),
    ],
    ..oracle::CABAL_STRONGHOLD
};
