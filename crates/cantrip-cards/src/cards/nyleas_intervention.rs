use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to X land cards, reveal them, put them into your hand, then shuffle." (CR 107.3a, 701.23).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::land_cards(select::up_to(item.x)), true)?;
    Ok(())
}

/// "Nylea's Intervention deals twice X damage to each creature with flying." (CR 107.3a, 120.3): one damage event of 2X.
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_with_flying(g, item, 2 * item.x)
}

static MODES: ModalDef = modes(&[
    mode(search, "Search your library for up to X land cards, reveal them, put them into your hand, then shuffle."),
    mode(damage, "Nylea's Intervention deals twice X damage to each creature with flying."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODES), ..oracle::NYLEAS_INTERVENTION };
