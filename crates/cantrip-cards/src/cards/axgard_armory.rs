use cantrip_api::*;
use cantrip_mechanics::{lands, library, mana, select};
use cantrip_oracle as oracle;

/// "Search your library for an Aura card and/or an Equipment card, reveal them, put them into your hand, then shuffle."
/// (CR 701.23, 701.23b): at most one of each, either may be left unfound.
fn search_for_an_aura_and_an_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const RULE: select::Selection = select::one_card_of_each_subtype::<{ lands::sub(Subtype::Aura) }, { lands::sub(Subtype::Equipment) }>("Aura and Equipment");
    library::find_to_hand(g, item.controller, item.object, RULE, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(
            cost("{1}{R}{R}{W}, {T}").and(SACRIFICE_THIS),
            search_for_an_aura_and_an_equipment,
            "{1}{R}{R}{W}, {T}, Sacrifice this land: Search your library for an Aura card and/or an Equipment card, reveal them, put them into your hand, then shuffle.",
        ),
    ],
    ..oracle::AXGARD_ARMORY
};
